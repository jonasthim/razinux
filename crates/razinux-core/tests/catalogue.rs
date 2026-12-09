use razinux_core::{
    backend::DeviceBackend,
    catalogue::*,
    device::*,
    mock::{MOUSE_ID, MockBackend},
};
#[test]
fn a_catalogue_remains_available_when_all_sample_devices_are_disconnected() {
    let mut backend = MockBackend::new();
    let before = backend.catalogue();
    assert!(before.demonstration);
    assert_eq!(before.models.len(), 3);
    backend.set_connected(MOUSE_ID, false).unwrap();
    assert_eq!(backend.catalogue(), before);
    assert!(before.matching(TypeFilter::Mice, " deathadder ").len() == 1);
    assert!(
        before
            .matching(TypeFilter::Headsets, "blackwidow")
            .is_empty()
    );
    assert!(before.matching(TypeFilter::Other, "").is_empty());
    assert_eq!(before.matching(TypeFilter::All, "V3").len(), 2);
}
#[test]
fn grouped_support_never_promotes_a_partially_mapped_capability_to_full() {
    let mut model = MockBackend::new().catalogue().models.remove(0);
    model.capabilities.clear();
    assert_eq!(model.level(Area::Performance), CapLevel::Absent);
    assert_eq!(model.support(), Support::RecognisedOnly);
    model
        .capabilities
        .insert(Capability::PollingRate, CapLevel::NotYet);
    assert_eq!(model.level(Area::Performance), CapLevel::NotYet);
    model
        .capabilities
        .insert(Capability::Sensitivity, CapLevel::Full);
    assert_eq!(model.level(Area::Performance), CapLevel::Partial);
    assert_eq!(model.support(), Support::PartlyMapped);
    model
        .capabilities
        .insert(Capability::PollingRate, CapLevel::Full);
    assert_eq!(model.level(Area::Performance), CapLevel::Full);
    model
        .capabilities
        .insert(Capability::OnboardProfiles, CapLevel::Partial);
    assert_eq!(model.support(), Support::PartlyMapped);
    assert_eq!(model.level(Area::Performance), CapLevel::Full);
}
