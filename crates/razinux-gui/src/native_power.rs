use crate::{native_read::ConnectionRead, workspace_connection::ServiceConfig};
use razinux_core::{inventory::UsbConnectionId, ipc::NagaPowerObservation};
use razinux_service::session::Client;

#[cfg(feature = "naga-power-write-lab")]
mod edit;

#[cfg(feature = "naga-power-write-lab")]
pub(crate) use edit::PowerField;

#[derive(Default)]
pub(crate) struct PowerRead {
    read: ConnectionRead<Readout>,
    #[cfg(feature = "naga-power-write-lab")]
    editor: edit::Editor,
}

struct Readout {
    observation: NagaPowerObservation,
    #[cfg(feature = "naga-power-write-lab")]
    editing_enabled: bool,
}

impl PowerRead {
    pub(crate) fn reading(&self) -> bool {
        self.read.pending()
    }

    pub(crate) fn pending(&self) -> bool {
        #[cfg(feature = "naga-power-write-lab")]
        if self.editor.apply.pending() {
            return true;
        }
        self.reading()
    }

    pub(crate) fn clear(&mut self) {
        self.read.clear();
        #[cfg(feature = "naga-power-write-lab")]
        self.editor.clear();
    }

    pub(crate) fn result(
        &self,
        id: UsbConnectionId,
    ) -> Option<Result<&NagaPowerObservation, &str>> {
        self.read
            .result(id)
            .map(|result| result.map(|read| &read.observation))
    }

    pub(crate) fn start(&mut self, handle: UsbConnectionId, config: &ServiceConfig) {
        if self.pending() || self.edit_active() {
            return;
        }
        self.read.start(
            handle,
            config,
            "power",
            Client::start_naga_power_read,
            |client, handle, job| {
                let Some(observation) = client.poll_naga_power_read(handle, job)? else {
                    return Ok(None);
                };
                Ok(Some(Readout {
                    observation,
                    #[cfg(feature = "naga-power-write-lab")]
                    editing_enabled: client.power_apply_available(handle).unwrap_or(false),
                }))
            },
        );
    }

    pub(crate) fn poll(&mut self, current: Option<UsbConnectionId>) {
        self.read.poll(current);
    }

    pub(crate) fn edit_active(&self) -> bool {
        #[cfg(feature = "naga-power-write-lab")]
        {
            self.editor.draft.is_some() || self.editor.apply.pending()
        }
        #[cfg(not(feature = "naga-power-write-lab"))]
        false
    }
}
