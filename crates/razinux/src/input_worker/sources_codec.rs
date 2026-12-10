use super::protocol::invalid;
use razinux_platform::input_sources::InputInventory;
use std::io;
pub(super) const MAX_CATALOG_BYTES: usize = 4 * 1024 * 1024;
pub(super) const SOURCE_CHUNK: usize = 512;
pub(super) fn encode_inventory(inventory: &InputInventory) -> io::Result<Vec<u8>> {
    inventory.validate()?;
    let bytes = serde_json::to_vec(inventory).map_err(io::Error::other)?;
    if bytes.len() > MAX_CATALOG_BYTES {
        return Err(invalid("Input catalogue exceeds document bound"));
    }
    Ok(bytes)
}
pub(super) fn decode_inventory(bytes: &[u8]) -> io::Result<InputInventory> {
    if bytes.is_empty() || bytes.len() > MAX_CATALOG_BYTES {
        return Err(invalid("Invalid input catalogue size"));
    }
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| invalid("Invalid input catalogue JSON"))?;
    if !value.is_object() {
        return Err(invalid("Input catalogue must be a named object"));
    }
    let sources = value
        .get("sources")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| invalid("Input catalogue sources missing"))?;
    for source in sources {
        if !source.is_object()
            || !source
                .get("capabilities")
                .is_some_and(serde_json::Value::is_object)
        {
            return Err(invalid("Input source/capabilities must be named objects"));
        }
        let selection = source
            .get("selection")
            .ok_or_else(|| invalid("Input source selection missing"))?;
        if !selection.is_object()
            || !selection
                .get("identity")
                .is_some_and(serde_json::Value::is_object)
            || !selection
                .get("node")
                .is_some_and(serde_json::Value::is_object)
        {
            return Err(invalid(
                "Input selection, identity and node stamp must be named objects",
            ));
        }
    }
    // Deserialize original bytes, so duplicate fields cannot disappear in Value.
    let inventory: InputInventory =
        serde_json::from_slice(bytes).map_err(|_| invalid("Invalid typed input catalogue"))?;
    inventory
        .validate()
        .map_err(|_| invalid("Invalid input catalogue fields or bounds"))?;
    Ok(inventory)
}
