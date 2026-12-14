//! Gracefully retire an idle resident using a known older session protocol.
use super::{FRAME_TIMEOUT, client::wire_error, deadline::Deadline, endpoint, invalid};
use crate::wire::{read_message, write_message};
use razinux_core::{
    ProfileId,
    ipc::{DirectoryIdentity, ErrorCode, Request, RequestBody, Response, ResponseBody, VERSION},
};
use serde::Deserialize;
use std::{
    fmt, io,
    os::unix::net::UnixStream,
    path::Path,
    thread,
    time::{Duration, Instant},
};

// Protocol 21 introduced the workspace-bound idle shutdown exchange. Newer
// versions use the same Status and ShutdownIdle envelopes during upgrades.
const FIRST_IDLE_SHUTDOWN_VERSION: u16 = 21;

#[derive(Debug)]
pub struct OutdatedSession(pub(super) u16);

impl fmt::Display for OutdatedSession {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "The resident is still using session protocol {}", self.0)
    }
}

impl std::error::Error for OutdatedSession {}

pub(super) fn is_retirable_rejection(reply: &Response) -> bool {
    reply.version < VERSION
        && (reply.version == 8 || reply.version >= 11)
        && matches!(
            reply.body,
            ResponseBody::Error {
                code: ErrorCode::UnsupportedVersion,
                ..
            }
        )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacyResponse {
    version: u16,
    request_id: u64,
    body: LegacyBody,
}

#[derive(Deserialize)]
#[serde(tag = "result", content = "data", rename_all = "snake_case")]
enum LegacyBody {
    Status(LegacyWorkspace),
    ShutdownAccepted,
    Error { code: ErrorCode, message: String },
}

#[derive(Deserialize)]
struct LegacyWorkspace {
    instance: ProfileId,
    active_connections: u16,
    workspace_ready: bool,
    workspace_directory: Option<DirectoryIdentity>,
}

/// Repeat the version probe and retire the same peer only when it reports
/// exclusive use of the expected workspace. No other old RPCs are issued.
pub fn retire_idle_outdated(runtime: &Path, expected: &DirectoryIdentity) -> io::Result<()> {
    retire_peer(endpoint::client(runtime)?, expected)
}

fn retire_peer(mut stream: UnixStream, expected: &DirectoryIdentity) -> io::Result<()> {
    let until = Instant::now() + FRAME_TIMEOUT;
    let mut wire = Deadline::until(&mut stream, until);
    write_message(&mut wire, &request(VERSION, 1, RequestBody::Status)).map_err(wire_error)?;
    let rejection: Response = read_message(&mut wire)
        .map_err(wire_error)?
        .ok_or_else(|| disconnected("Session changed before upgrade recovery"))?;
    if rejection.request_id != 1 || !is_retirable_rejection(&rejection) {
        return Err(invalid("Session changed before upgrade recovery"));
    }

    let version = rejection.version;
    for id in 2..=6 {
        let LegacyBody::Status(status) =
            exchange(&mut stream, until, version, id, RequestBody::Status)?
        else {
            return Err(invalid("Unexpected status from outdated session"));
        };
        if status.instance.is_nil()
            || !status.workspace_ready
            || status.workspace_directory.as_ref() != Some(expected)
        {
            return Err(invalid("The outdated resident does not own this workspace"));
        }
        if status.active_connections == 1 {
            let shutdown = if version >= FIRST_IDLE_SHUTDOWN_VERSION {
                RequestBody::ShutdownIdle {
                    instance: status.instance,
                    workspace: expected.clone(),
                }
            } else {
                RequestBody::Shutdown
            };
            return match exchange(&mut stream, until, version, id + 1, shutdown)? {
                LegacyBody::ShutdownAccepted => Ok(()),
                LegacyBody::Error {
                    code: ErrorCode::Busy,
                    message,
                } => Err(io::Error::new(io::ErrorKind::WouldBlock, message)),
                LegacyBody::Error { message, .. } => Err(invalid(message)),
                LegacyBody::Status(_) => {
                    Err(invalid("The outdated resident did not confirm shutdown"))
                }
            };
        }
        // Startup probes on other short-lived connections may still be closing.
        thread::sleep(Duration::from_millis(40));
    }
    Err(io::Error::new(
        io::ErrorKind::WouldBlock,
        "The outdated resident reports other active connections. Close them before retrying",
    ))
}

fn request(version: u16, request_id: u64, body: RequestBody) -> Request {
    Request {
        version,
        request_id,
        body,
    }
}

fn exchange(
    stream: &mut UnixStream,
    until: Instant,
    version: u16,
    id: u64,
    body: RequestBody,
) -> io::Result<LegacyBody> {
    let mut wire = Deadline::until(stream, until);
    write_message(&mut wire, &request(version, id, body)).map_err(wire_error)?;
    let reply: LegacyResponse = read_message(&mut wire)
        .map_err(wire_error)?
        .ok_or_else(|| disconnected("The outdated resident disconnected during recovery"))?;
    if reply.version != version || reply.request_id != id {
        return Err(invalid(
            "Upgrade response version or request identity does not match",
        ));
    }
    Ok(reply.body)
}

fn disconnected(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::UnexpectedEof, message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn workspace() -> DirectoryIdentity {
        DirectoryIdentity {
            device: 2,
            inode: 3,
        }
    }

    struct Peer {
        version: u16,
        probe_id: u64,
        workspace: DirectoryIdentity,
        connections: u16,
        status_requests: usize,
        shutdown_reply: Option<ResponseBody>,
    }

    impl Default for Peer {
        fn default() -> Self {
            Self {
                version: 8,
                probe_id: 1,
                workspace: workspace(),
                connections: 1,
                status_requests: 1,
                shutdown_reply: Some(ResponseBody::ShutdownAccepted),
            }
        }
    }

    fn exchange_with(peer: Peer) -> io::Result<()> {
        let (client, mut old) = UnixStream::pair().unwrap();
        old.set_read_timeout(Some(FRAME_TIMEOUT)).unwrap();
        let daemon = thread::spawn(move || {
            let probe: Request = read_message(&mut old).unwrap().unwrap();
            assert_eq!(probe, request(VERSION, 1, RequestBody::Status));
            write_message(
                &mut old,
                &Response {
                    version: peer.version,
                    request_id: peer.probe_id,
                    body: ResponseBody::Error {
                        code: ErrorCode::UnsupportedVersion,
                        message: "Unsupported session protocol version".into(),
                    },
                },
            )
            .unwrap();

            let instance = ProfileId::new_v4();
            for id in 2..2 + peer.status_requests as u64 {
                assert_eq!(
                    read_message::<Request>(&mut old).unwrap(),
                    Some(request(peer.version, id, RequestBody::Status))
                );
                write_message(
                    &mut old,
                    &json!({
                        "version": peer.version,
                        "request_id": id,
                        "body": {"result": "status", "data": {
                            "instance": instance,
                            "active_connections": peer.connections,
                            "workspace_ready": true,
                            "workspace_directory": peer.workspace,
                            "device_control_ready": false
                        }}
                    }),
                )
                .unwrap();
            }
            if let Some(body) = peer.shutdown_reply {
                let id = 2 + peer.status_requests as u64;
                let expected_shutdown = if peer.version >= FIRST_IDLE_SHUTDOWN_VERSION {
                    RequestBody::ShutdownIdle {
                        instance,
                        workspace: peer.workspace,
                    }
                } else {
                    RequestBody::Shutdown
                };
                assert_eq!(
                    read_message::<Request>(&mut old).unwrap(),
                    Some(request(peer.version, id, expected_shutdown)),
                );
                write_message(
                    &mut old,
                    &Response {
                        version: peer.version,
                        request_id: id,
                        body,
                    },
                )
                .unwrap();
            }
            assert_eq!(read_message::<Request>(&mut old).unwrap(), None);
        });

        let result = retire_peer(client, &workspace());
        daemon.join().unwrap();
        result
    }

    #[test]
    fn acknowledges_graceful_shutdown_only_for_the_idle_expected_workspace() {
        for version in std::iter::once(8).chain(11..VERSION) {
            exchange_with(Peer {
                version,
                ..Peer::default()
            })
            .unwrap();
        }
    }

    #[test]
    fn refuses_a_busy_resident_or_the_wrong_workspace_without_sending_shutdown() {
        let other_workspace = exchange_with(Peer {
            workspace: DirectoryIdentity {
                device: 2,
                inode: 4,
            },
            shutdown_reply: None,
            ..Peer::default()
        })
        .unwrap_err();
        assert_eq!(other_workspace.kind(), io::ErrorKind::InvalidData);

        let busy = exchange_with(Peer {
            connections: 2,
            status_requests: 5,
            shutdown_reply: None,
            ..Peer::default()
        })
        .unwrap_err();
        assert_eq!(busy.kind(), io::ErrorKind::WouldBlock);
    }

    #[test]
    fn preserves_an_equalizer_route_after_its_client_disconnects() {
        let message = "Stop the equaliser route before restarting the resident";
        for version in FIRST_IDLE_SHUTDOWN_VERSION..VERSION {
            let error = exchange_with(Peer {
                version,
                shutdown_reply: Some(ResponseBody::Error {
                    code: ErrorCode::Busy,
                    message: message.into(),
                }),
                ..Peer::default()
            })
            .unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::WouldBlock);
            assert_eq!(error.to_string(), message);
        }
    }

    #[test]
    fn rejects_other_versions_and_unmatched_responses_without_downgrading() {
        for (version, probe_id) in [
            (VERSION + 1, 1),
            (VERSION, 1),
            (10, 1),
            (9, 1),
            (8, 7),
            (11, 7),
            (41, 7),
            (44, 7),
        ] {
            let error = exchange_with(Peer {
                version,
                probe_id,
                status_requests: 0,
                shutdown_reply: None,
                ..Peer::default()
            })
            .unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        }
    }
}
