//! Keyboard onboard key and metadata transactions for the USB lab.
//! The caller owns a verified connection generation and supplies the complete
//! observed mapping or a separately derived hash. This module has no physical
//! admission path.

use super::{
    Assignment, Command, KeyPosition, RequestError, Response, ResponseError, SingleAssignmentSize,
};
use crate::{
    frame25::{Protocol25Encoder, ReplyError, decode_reply},
    profiles25::{ProfileMetadata, hash_write},
    protocol25::CommandStatus,
};
use std::num::NonZeroU8;

pub mod batch;
mod observed;
pub mod snapshot;
pub use observed::ObservedMappingError;

const KEYBOARD_FUNCTION: u8 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Layer {
    Normal,
    Hypershift,
}

impl Layer {
    const fn mode(self) -> u8 {
        match self {
            Self::Normal => 0,
            Self::Hypershift => 1,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum PlanError {
    UnchangedKey,
    Hash(hash_write::PlanError),
}

#[derive(Debug, PartialEq, Eq)]
pub enum KeyError<E> {
    Encode(RequestError),
    Transport(E),
    WireReply(ReplyError),
    Decode(ResponseError),
    AssignmentMismatch,
    UnsupportedAssignment,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ApplyError<E> {
    BeforeKeyWrite(KeyError<E>),
    MetadataBaseline(hash_write::ApplyError<E>),
    KeyWriteRefused,
    KeyWriteUnconfirmed(KeyError<E>),
    KeyUnconfirmed(KeyError<E>),
    MetadataUnconfirmed(hash_write::ApplyError<E>),
    FinalKeyUnconfirmed(KeyError<E>),
}

/// A plain keyboard assignment contains the modifier byte and key usage.
/// Expected pairs are ordered Normal, then Hypershift.
pub struct OnboardKeyEdit {
    slot: NonZeroU8,
    key_id: u8,
    layer: Layer,
    baseline: [[u8; 2]; 2],
    edited: [[u8; 2]; 2],
    hash: hash_write::MappingHashEdit,
}

impl OnboardKeyEdit {
    pub fn new(
        metadata: &ProfileMetadata,
        key_id: u8,
        layer: Layer,
        baseline: [[u8; 2]; 2],
        new_usage: u8,
        new_hash: [u8; 6],
    ) -> Result<Self, PlanError> {
        let mut edited = baseline;
        let usage = &mut edited[usize::from(layer.mode())][1];
        if *usage == new_usage {
            return Err(PlanError::UnchangedKey);
        }
        *usage = new_usage;
        Ok(Self {
            slot: metadata.slot(),
            key_id,
            layer,
            baseline,
            edited,
            hash: hash_write::MappingHashEdit::new(metadata, new_hash).map_err(PlanError::Hash)?,
        })
    }

    pub fn restore(&self) -> Self {
        Self {
            slot: self.slot,
            key_id: self.key_id,
            layer: self.layer,
            baseline: self.edited,
            edited: self.baseline,
            hash: self.hash.restore(),
        }
    }

    /// Validate both layer replies and the metadata baseline before the key
    /// write. Confirm both layers before and after the metadata transaction.
    /// Any uncertainty after the first write requires a fresh observation.
    pub fn apply_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<ProfileMetadata, ApplyError<E>> {
        self.verify_baseline(encoder, &mut exchange)?;
        self.apply_verified(encoder, &mut exchange, |_, _| Ok(()))
    }

    fn apply_verified<E, T>(
        &self,
        encoder: &mut Protocol25Encoder,
        exchange: &mut T,
        before_metadata: impl FnOnce(&mut Protocol25Encoder, &mut T) -> Result<(), E>,
    ) -> Result<ProfileMetadata, ApplyError<E>>
    where
        T: FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    {
        let write = Command::Write {
            class_id: self.slot.get(),
            key: KeyPosition {
                id: self.key_id,
                mode: self.layer.mode(),
            },
            function_id: KEYBOARD_FUNCTION,
            data: &self.edited[usize::from(self.layer.mode())],
            size: SingleAssignmentSize::Onboard,
        };
        let mut raw = [0; 91];
        match perform(write, encoder, exchange, &mut raw).map(|_| ()) {
            Ok(()) => {}
            Err(KeyError::Decode(ResponseError::DeviceStatus(CommandStatus::Failed)))
                if raw[1] == 3
                    && raw[6] == 10
                    && raw[9..12] == [self.slot.get(), self.key_id, self.layer.mode()] =>
            {
                return Err(ApplyError::KeyWriteRefused);
            }
            Err(error) => return Err(ApplyError::KeyWriteUnconfirmed(error)),
        }
        self.require_key_pair(self.edited, encoder, exchange)
            .map_err(ApplyError::KeyUnconfirmed)?;

        let metadata = self
            .hash
            .apply_with_guard(encoder, exchange, before_metadata)
            .map_err(ApplyError::MetadataUnconfirmed)?;
        self.require_key_pair(self.edited, encoder, exchange)
            .map_err(ApplyError::FinalKeyUnconfirmed)?;
        Ok(metadata)
    }

    fn verify_baseline<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<(), ApplyError<E>> {
        self.require_key_pair(self.baseline, encoder, exchange)
            .map_err(ApplyError::BeforeKeyWrite)?;
        self.hash
            .verify_baseline(encoder, exchange)
            .map_err(ApplyError::MetadataBaseline)
    }

    fn require_key_pair<E>(
        &self,
        expected: [[u8; 2]; 2],
        encoder: &mut Protocol25Encoder,
        exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<(), KeyError<E>> {
        for (layer, [modifiers, usage]) in
            [Layer::Normal, Layer::Hypershift].into_iter().zip(expected)
        {
            let key = KeyPosition {
                id: self.key_id,
                mode: layer.mode(),
            };
            let read = Command::Read {
                class_id: self.slot.get(),
                key,
                size: SingleAssignmentSize::Onboard,
            };
            let mut raw = [0; 91];
            let response = perform(read, encoder, exchange, &mut raw)?;
            let Response::Single {
                class_id,
                assignment:
                    Assignment {
                        key: returned_key,
                        function_id: KEYBOARD_FUNCTION,
                        reported_size: 2,
                        data: [returned_modifiers, returned_usage, 0, 0, 0],
                    },
            } = response
            else {
                return Err(KeyError::UnsupportedAssignment);
            };
            if class_id != self.slot.get()
                || returned_key != key
                || [*returned_modifiers, *returned_usage] != [modifiers, usage]
            {
                return Err(KeyError::AssignmentMismatch);
            }
        }
        Ok(())
    }
}

fn perform<'a, E>(
    command: Command<'_>,
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    raw: &'a mut [u8; 91],
) -> Result<Response<'a>, KeyError<E>> {
    let request = command.encode(encoder).map_err(KeyError::Encode)?;
    *raw = exchange(&request).map_err(KeyError::Transport)?;
    let reply = decode_reply(raw, &request).map_err(KeyError::WireReply)?;
    command.decode(reply).map_err(KeyError::Decode)
}
