//! Bounded length-prefixed messages for private local sockets.
use razinux_core::ipc::MAX_FRAME;
use serde::{Serialize, de::DeserializeOwned};
use std::io::{self, Read, Write};
#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Json(serde_json::Error),
    Length(usize),
    Shape,
}
impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}
pub fn write_message(writer: &mut impl Write, message: &impl Serialize) -> Result<(), Error> {
    let body = serde_json::to_vec(message)?;
    if body.is_empty() || body.len() > MAX_FRAME {
        return Err(Error::Length(body.len()));
    }
    writer.write_all(&(body.len() as u32).to_le_bytes())?;
    writer.write_all(&body)?;
    Ok(())
}
pub fn read_message<T: DeserializeOwned>(reader: &mut impl Read) -> Result<Option<T>, Error> {
    let mut prefix = [0; 4];
    match reader.read_exact(&mut prefix[..1]) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(error) => return Err(error.into()),
    }
    reader.read_exact(&mut prefix[1..])?;
    let length = u32::from_le_bytes(prefix) as usize;
    if length == 0 || length > MAX_FRAME {
        return Err(Error::Length(length));
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    recording_shape(&body)?;
    Ok(Some(serde_json::from_slice(&body)?))
}

// Derived struct deserializers also accept positional sequences. Recording's
// new wire objects are explicitly named; deserialize the ORIGINAL bytes below
// so this shape projection never erases duplicate fields before typed decoding.
fn recording_shape(bytes: &[u8]) -> Result<(), Error> {
    use serde_json::Value;
    let value: Value = serde_json::from_slice(bytes)?;
    let body = value
        .get("body")
        .or_else(|| value.as_array().and_then(|a| a.get(2)));
    let Some(body) = body else {
        return Ok(());
    };
    let tag = body
        .get("operation")
        .or_else(|| body.get("result"))
        .or_else(|| body.as_array().and_then(|a| a.first()))
        .and_then(Value::as_str);
    if tag.is_none_or(|t| !t.starts_with("recording_")) {
        return Ok(());
    }
    if !value.is_object() || !body.is_object() {
        return Err(Error::Shape);
    }
    let data = body
        .get("arguments")
        .or_else(|| body.get("data"))
        .ok_or(Error::Shape)?;
    if !data.is_object() {
        return Err(Error::Shape);
    }
    if data.get("source").is_some_and(|s| s.is_array()) {
        return Err(Error::Shape);
    }
    if data
        .get("steps")
        .and_then(Value::as_array)
        .is_some_and(|s| s.iter().any(|v| !v.is_object()))
    {
        return Err(Error::Shape);
    }
    Ok(())
}
