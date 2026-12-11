use super::{BTreeMap, CapLevel, Capability, Catalogue, DeviceKind, ModelSupport, Support};
use std::sync::OnceLock;

const REFERENCE: &str = include_str!("../../../../docs/research/device-catalog.csv");

pub(super) fn catalogue() -> &'static Catalogue {
    static CATALOGUE: OnceLock<Catalogue> = OnceLock::new();
    CATALOGUE.get_or_init(|| {
        let mut models = REFERENCE
            .lines()
            .skip(1)
            .filter_map(model_from_row)
            .map(|model| {
                (
                    model.support() == Support::RecognisedOnly,
                    model.model.to_lowercase(),
                    model,
                )
            })
            .collect::<Vec<_>>();
        models.sort_by(|left, right| (&left.0, &left.1).cmp(&(&right.0, &right.1)));
        models.dedup_by(|left, right| left.1 == right.1 && left.2.kind == right.2.kind);
        Catalogue {
            demonstration: false,
            models: models.into_iter().map(|(_, _, model)| model).collect(),
        }
    })
}

fn model_from_row(row: &str) -> Option<ModelSupport> {
    // The pinned projection uses plain fields for ID, name and icon family.
    // Later CSV fields may be quoted and do not enter the application.
    let mut fields = row.splitn(4, ',');
    let product: u16 = fields.next()?.parse().ok()?;
    let name = fields.next()?.trim();
    let family = fields.next()?.trim();
    if name.contains('"') || family.contains('"') {
        return None;
    }
    let kind = match (product, family) {
        (_, "MOUSE" | "MOUSEPLUSMAT") => DeviceKind::Mouse,
        (_, "KEYBOARD" | "KEYPAD") => DeviceKind::Keyboard,
        (_, "MOUSEMAT") => DeviceKind::Mat,
        (126 | 164 | 241 | 3873 | 3922 | 3932, "ACCESSORY") => DeviceKind::Dock,
        (1312 | 1321, "AUDIO") => DeviceKind::Other,
        (_, "AUDIO" | "AUDIO_EARBUDS" | "AUDIO_EARPHONES") => DeviceKind::Headset,
        _ => DeviceKind::Other,
    };
    use Capability::*;
    // Product IDs are the published application catalog identifiers. They
    // cannot route USB requests. See the compatibility ledger for scope.
    let measured: &[Capability] = match product {
        138 => &[Lighting, Sensitivity, PollingRate],
        143 => &[
            Lighting,
            Sensitivity,
            PollingRate,
            Power,
            Buttons,
            Battery,
            OnboardProfiles,
        ],
        _ => &[],
    };
    Some(ModelSupport {
        model: if name.is_empty() {
            format!("Razer product {product}")
        } else {
            name.to_owned()
        },
        kind,
        capabilities: BTreeMap::from_iter(
            measured
                .iter()
                .map(|&capability| (capability, CapLevel::Partial)),
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pinned_catalogue_row_has_readable_identity_fields() {
        let parsed = REFERENCE
            .lines()
            .skip(1)
            .map(model_from_row)
            .collect::<Vec<_>>();
        assert_eq!(parsed.len(), 336);
        assert!(parsed.iter().all(Option::is_some));
        let models = &catalogue().models;
        assert_eq!(models.len(), 297);
        assert_eq!(
            models
                .iter()
                .filter(|model| model.support() == Support::PartlyMapped)
                .count(),
            2
        );
        assert!(
            !models
                .iter()
                .any(|model| model.support() == Support::FullyMapped)
        );
        assert_eq!(
            models
                .iter()
                .filter(|model| model.model == "Razer Blade 14")
                .count(),
            1
        );
        assert!(
            models
                .iter()
                .any(|model| model.model == "Razer product 680")
        );
    }
}
