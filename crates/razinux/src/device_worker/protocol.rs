use razinux_core::ProfileId;
use razinux_platform::hid::ControlToken;
use razinux_protocol::naga_pro::{Query, Response};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Operation {
    ReadDpi {
        target: super::dpi::Target,
        runtime: PathBuf,
    },
    InventoryBegin {},
    InventoryRead {
        snapshot: ProfileId,
        offset: u32,
    },
    Hello {},
    Open {
        expected: ControlToken,
        runtime: PathBuf,
    },
    Query {
        query: Query,
    },
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "result", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Reply {
    Dpi {
        observation: razinux_core::ipc::DpiObservation,
    },
    InventoryStarted {
        snapshot: ProfileId,
        length: u32,
    },
    InventoryChunk {
        snapshot: ProfileId,
        offset: u32,
        bytes: Vec<u8>,
        finished: bool,
    },
    Hello {
        parent_pid: u32,
        termination_guard: bool,
    },
    Ready {},
    Data {
        value: Response,
    },
    Failed {
        message: String,
    },
}
