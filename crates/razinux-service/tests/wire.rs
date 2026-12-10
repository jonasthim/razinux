use razinux_core::ipc::{MAX_FRAME, Request, RequestBody, VERSION};
use razinux_service::wire::{Error, read_message, write_message};
use std::{
    io::{Cursor, Write},
    net::Shutdown,
    os::unix::net::UnixStream,
};
#[test]
fn real_unix_stream_roundtrip_preserves_request_identity_and_type() {
    let (a, mut b) = UnixStream::pair().unwrap();
    let mut a = a;
    let request = Request {
        version: VERSION,
        request_id: 27,
        body: RequestBody::Ping,
    };
    write_message(&mut a, &request).unwrap();
    a.shutdown(Shutdown::Write).unwrap();
    assert_eq!(read_message::<Request>(&mut b).unwrap(), Some(request));
    assert_eq!(read_message::<Request>(&mut b).unwrap(), None);
}
#[test]
fn malformed_lengths_fail_before_reading_or_allocating_the_body() {
    for length in [0u32, MAX_FRAME as u32 + 1, u32::MAX] {
        let mut input = Cursor::new(length.to_le_bytes());
        assert!(
            matches!(read_message::<Request>(&mut input),Err(Error::Length(n)) if n==length as usize)
        );
        assert_eq!(input.position(), 4);
    }
}
#[test]
fn clean_eof_is_distinct_from_a_truncated_header_or_body() {
    assert_eq!(read_message::<Request>(&mut Cursor::new([])).unwrap(), None);
    for n in 1..4 {
        assert!(matches!(
            read_message::<Request>(&mut Cursor::new(vec![1; n])),
            Err(Error::Io(_))
        ));
    }
    let mut body = 10u32.to_le_bytes().to_vec();
    body.extend_from_slice(b"{}");
    assert!(matches!(
        read_message::<Request>(&mut Cursor::new(body)),
        Err(Error::Io(_))
    ));
}
#[test]
fn malformed_json_and_unknown_fields_are_rejected() {
    for body in [
        b"not json".as_slice(),
        br#"{"version":1,"request_id":1,"body":{"operation":"ping"},"unexpected":true}"#.as_slice(),
        br#"{"version":1,"request_id":1,"body":{"operation":"unknown"}}"#.as_slice(),
    ] {
        let mut input = (body.len() as u32).to_le_bytes().to_vec();
        input.extend_from_slice(body);
        assert!(matches!(
            read_message::<Request>(&mut Cursor::new(input)),
            Err(Error::Json(_))
        ));
    }
}
#[test]
fn oversized_serialized_messages_write_no_partial_header() {
    let mut output = vec![];
    assert!(matches!(
        write_message(&mut output, &"x".repeat(MAX_FRAME)),
        Err(Error::Length(_))
    ));
    assert!(output.is_empty());
}
#[test]
fn exact_maximum_body_and_two_frames_are_read_without_overconsumption() {
    let text = "x".repeat(MAX_FRAME - 2);
    let mut output = vec![];
    write_message(&mut output, &text).unwrap();
    write_message(&mut output, &7u8).unwrap();
    let mut input = Cursor::new(output);
    assert_eq!(read_message::<String>(&mut input).unwrap(), Some(text));
    assert_eq!(read_message::<u8>(&mut input).unwrap(), Some(7));
    assert_eq!(read_message::<u8>(&mut input).unwrap(), None);
}
#[test]
fn a_closed_socket_returns_an_error_without_panicking() {
    let (mut a, b) = UnixStream::pair().unwrap();
    drop(b);
    assert!(matches!(
        write_message(
            &mut a,
            &Request {
                version: VERSION,
                request_id: 1,
                body: RequestBody::Ping
            }
        ),
        Err(Error::Io(_))
    ));
    let _ = a.flush();
}

#[test]
fn recording_wire_rejects_positional_envelopes_arguments_and_nested_results() {
    use razinux_core::{ProfileId, ipc::Response};
    let id = ProfileId::new_v4().to_string();
    for body in [
        format!(
            r#"{{"version":7,"request_id":1,"body":["recording_start",{{"source":"{id}","consent":true,"stop":{{"kind":"external"}}}}]}}"#
        ),
        format!(
            r#"{{"version":7,"request_id":1,"body":{{"operation":"recording_start","arguments":["{id}",true,{{"kind":"external"}}]}}}}"#
        ),
        format!(
            r#"[7,1,{{"operation":"recording_start","arguments":{{"source":"{id}","consent":true,"stop":{{"kind":"external"}}}}}}]"#
        ),
        format!(
            r#"{{"version":7,"request_id":1,"body":{{"operation":"recording_start","arguments":{{"source":"{id}","source":"{id}","consent":true,"stop":{{"kind":"external"}}}}}}}}"#
        ),
    ] {
        let mut bytes = (body.len() as u32).to_le_bytes().to_vec();
        bytes.extend(body.bytes());
        assert!(
            read_message::<Request>(&mut Cursor::new(bytes)).is_err(),
            "{body}"
        );
    }
    for body in [
        r#"{"version":7,"request_id":1,"body":["recording_cancelled",{}]}"#.to_owned(),
        format!(
            r#"{{"version":7,"request_id":1,"body":{{"result":"recording_status","data":["{id}","completed",0,{{"kind":"external"}}]}}}}"#
        ),
        format!(
            r#"{{"version":7,"request_id":1,"body":{{"result":"recording_source","data":{{"catalogue":"{id}","offset":0,"source":["{id}",[47,97],null]}}}}}}"#
        ),
        format!(
            r#"{{"version":7,"request_id":1,"body":{{"result":"recording_steps","data":{{"recording":"{id}","offset":0,"total":1,"steps":[[0,{{"KeyDown":{{"namespace":"linux_evdev","code":30}}}}]]}}}}}}"#
        ),
    ] {
        let mut bytes = (body.len() as u32).to_le_bytes().to_vec();
        bytes.extend(body.bytes());
        assert!(
            read_message::<Response>(&mut Cursor::new(bytes)).is_err(),
            "{body}"
        );
    }
}
