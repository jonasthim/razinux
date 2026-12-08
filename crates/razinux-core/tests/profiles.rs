use razinux_core::{DeviceFamily, NagaSettings, Profile, ValidationError};
#[test]
fn fresh_profiles_have_independent_ids_and_source_backed_default_intent() {
    let a = Profile::new("Default".into(), NagaSettings::default()).unwrap();
    let b = Profile::new("Default".into(), NagaSettings::default()).unwrap();
    assert_ne!(a.id, b.id);
    assert_eq!(a.revision, 1);
    assert_eq!(a.family, DeviceFamily::NagaPro);
    assert_eq!(
        a.settings,
        NagaSettings {
            dpi_x: 1600,
            dpi_y: 1600,
            polling_hz: 1000
        }
    );
    assert!(a.validate().is_ok());
}
#[test]
fn rejects_invalid_setting_intent_before_it_can_be_saved() {
    for value in [0, 50, 101, 19999, 20001, u16::MAX] {
        for settings in [
            NagaSettings {
                dpi_x: value,
                ..Default::default()
            },
            NagaSettings {
                dpi_y: value,
                ..Default::default()
            },
        ] {
            assert_eq!(
                Profile::new("Profile".into(), settings),
                Err(ValidationError::Dpi(value))
            );
        }
    }
    for rate in [0, 100, 250, 333, 8000] {
        assert_eq!(
            Profile::new(
                "Profile".into(),
                NagaSettings {
                    polling_hz: rate,
                    ..Default::default()
                }
            ),
            Err(ValidationError::Polling(rate))
        );
    }
}
#[test]
fn bounds_names_and_validates_rehydrated_record_identity_and_revision() {
    for name in [
        "".to_owned(),
        " \n\t".to_owned(),
        "A\nB".to_owned(),
        "x".repeat(129),
    ] {
        assert_eq!(
            Profile::new(name, NagaSettings::default()),
            Err(ValidationError::Name)
        );
    }
    let mut p = Profile::new("å".repeat(128), NagaSettings::default()).unwrap();
    p.revision = 0;
    assert_eq!(p.validate(), Err(ValidationError::Revision));
    p.revision = 1;
    p.id = Default::default();
    assert_eq!(p.validate(), Err(ValidationError::Id));
}
