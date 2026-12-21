use razinux_core::{synapse4::Synapse4File, workspace::ProfileBundle};

#[test]
fn measured_mouse_defaults_match_all_original_stock_imports() {
    assert_eq!(ProfileBundle::measured_mouse_stock_models().count(), 66);
    for (product, hyperspeed, bytes) in [
        (
            199,
            false,
            include_bytes!("fixtures/pro-click-app-stock-199.synapse4").as_slice(),
        ),
        (
            208,
            false,
            include_bytes!("fixtures/pro-click-app-stock-208.synapse4").as_slice(),
        ),
        (
            148,
            true,
            include_bytes!("fixtures/hyperspeed-stock-148.synapse4").as_slice(),
        ),
        (
            180,
            true,
            include_bytes!("fixtures/hyperspeed-stock-180.synapse4").as_slice(),
        ),
        (
            224,
            true,
            include_bytes!("fixtures/hyperspeed-stock-224.synapse4").as_slice(),
        ),
        (
            103,
            false,
            include_bytes!("fixtures/legacy-pro-stock-103.synapse4").as_slice(),
        ),
        (
            122,
            false,
            include_bytes!("fixtures/legacy-pro-stock-122.synapse4").as_slice(),
        ),
        (
            124,
            false,
            include_bytes!("fixtures/legacy-pro-stock-124.synapse4").as_slice(),
        ),
        (
            165,
            false,
            include_bytes!("fixtures/legacy-pro-stock-165.synapse4").as_slice(),
        ),
        (
            170,
            false,
            include_bytes!("fixtures/legacy-pro-stock-170.synapse4").as_slice(),
        ),
        (
            185,
            false,
            include_bytes!("fixtures/legacy-pro-stock-185.synapse4").as_slice(),
        ),
        (
            100,
            false,
            include_bytes!("fixtures/legacy-wired-stock-100.synapse4").as_slice(),
        ),
        (
            101,
            false,
            include_bytes!("fixtures/legacy-wired-stock-101.synapse4").as_slice(),
        ),
        (
            108,
            false,
            include_bytes!("fixtures/legacy-wired-stock-108.synapse4").as_slice(),
        ),
        (
            110,
            false,
            include_bytes!("fixtures/legacy-wired-stock-110.synapse4").as_slice(),
        ),
        (
            113,
            false,
            include_bytes!("fixtures/legacy-wired-stock-113.synapse4").as_slice(),
        ),
        (
            120,
            false,
            include_bytes!("fixtures/legacy-wired-stock-120.synapse4").as_slice(),
        ),
        (
            132,
            false,
            include_bytes!("fixtures/legacy-wired-stock-132.synapse4").as_slice(),
        ),
        (
            133,
            false,
            include_bytes!("fixtures/legacy-wired-stock-133.synapse4").as_slice(),
        ),
        (
            140,
            false,
            include_bytes!("fixtures/legacy-wired-stock-140.synapse4").as_slice(),
        ),
        (
            141,
            false,
            include_bytes!("fixtures/legacy-wired-stock-141.synapse4").as_slice(),
        ),
        (
            147,
            false,
            include_bytes!("fixtures/legacy-wired-stock-147.synapse4").as_slice(),
        ),
        (
            150,
            false,
            include_bytes!("fixtures/legacy-wired-stock-150.synapse4").as_slice(),
        ),
        (
            152,
            false,
            include_bytes!("fixtures/legacy-wired-stock-152.synapse4").as_slice(),
        ),
        (
            70,
            false,
            include_bytes!("fixtures/legacy-wired-stock-70.synapse4").as_slice(),
        ),
        (
            80,
            false,
            include_bytes!("fixtures/legacy-wired-stock-80.synapse4").as_slice(),
        ),
        (
            83,
            false,
            include_bytes!("fixtures/legacy-wired-stock-83.synapse4").as_slice(),
        ),
        (
            92,
            false,
            include_bytes!("fixtures/legacy-wired-stock-92.synapse4").as_slice(),
        ),
        (
            96,
            false,
            include_bytes!("fixtures/legacy-wired-stock-96.synapse4").as_slice(),
        ),
        (
            99,
            false,
            include_bytes!("fixtures/legacy-wired-stock-99.synapse4").as_slice(),
        ),
        (
            145,
            false,
            include_bytes!("fixtures/modern-mouse-stock-145.synapse4").as_slice(),
        ),
        (
            163,
            false,
            include_bytes!("fixtures/modern-mouse-stock-163.synapse4").as_slice(),
        ),
        (
            178,
            false,
            include_bytes!("fixtures/modern-mouse-stock-178.synapse4").as_slice(),
        ),
        (
            184,
            false,
            include_bytes!("fixtures/modern-mouse-stock-184.synapse4").as_slice(),
        ),
        (
            190,
            false,
            include_bytes!("fixtures/modern-mouse-stock-190.synapse4").as_slice(),
        ),
        (
            229,
            false,
            include_bytes!("fixtures/modern-mouse-stock-229.synapse4").as_slice(),
        ),
        (
            106,
            false,
            include_bytes!("fixtures/older-mouse-stock-106.synapse4").as_slice(),
        ),
        (
            107,
            false,
            include_bytes!("fixtures/older-mouse-stock-107.synapse4").as_slice(),
        ),
        (
            112,
            false,
            include_bytes!("fixtures/older-mouse-stock-112.synapse4").as_slice(),
        ),
        (
            115,
            false,
            include_bytes!("fixtures/older-mouse-stock-115.synapse4").as_slice(),
        ),
        (
            116,
            false,
            include_bytes!("fixtures/older-mouse-stock-116.synapse4").as_slice(),
        ),
        (
            117,
            false,
            include_bytes!("fixtures/older-mouse-stock-117.synapse4").as_slice(),
        ),
        (
            128,
            false,
            include_bytes!("fixtures/older-mouse-stock-128.synapse4").as_slice(),
        ),
        (
            131,
            false,
            include_bytes!("fixtures/older-mouse-stock-131.synapse4").as_slice(),
        ),
        (
            134,
            false,
            include_bytes!("fixtures/older-mouse-stock-134.synapse4").as_slice(),
        ),
        (
            154,
            false,
            include_bytes!("fixtures/older-mouse-stock-154.synapse4").as_slice(),
        ),
        (
            156,
            false,
            include_bytes!("fixtures/older-mouse-stock-156.synapse4").as_slice(),
        ),
        (
            158,
            false,
            include_bytes!("fixtures/older-mouse-stock-158.synapse4").as_slice(),
        ),
        (
            161,
            false,
            include_bytes!("fixtures/older-mouse-stock-161.synapse4").as_slice(),
        ),
        (
            203,
            false,
            include_bytes!("fixtures/older-mouse-stock-203.synapse4").as_slice(),
        ),
        (
            204,
            false,
            include_bytes!("fixtures/older-mouse-stock-204.synapse4").as_slice(),
        ),
        (
            211,
            false,
            include_bytes!("fixtures/older-mouse-stock-211.synapse4").as_slice(),
        ),
        (
            214,
            false,
            include_bytes!("fixtures/older-mouse-stock-214.synapse4").as_slice(),
        ),
        (
            218,
            false,
            include_bytes!("fixtures/older-mouse-stock-218.synapse4").as_slice(),
        ),
        (
            221,
            false,
            include_bytes!("fixtures/older-mouse-stock-221.synapse4").as_slice(),
        ),
        (
            222,
            false,
            include_bytes!("fixtures/older-mouse-stock-222.synapse4").as_slice(),
        ),
        (
            226,
            false,
            include_bytes!("fixtures/older-mouse-stock-226.synapse4").as_slice(),
        ),
        (
            231,
            false,
            include_bytes!("fixtures/older-mouse-stock-231.synapse4").as_slice(),
        ),
        (
            235,
            false,
            include_bytes!("fixtures/older-mouse-stock-235.synapse4").as_slice(),
        ),
        (
            239,
            false,
            include_bytes!("fixtures/older-mouse-stock-239.synapse4").as_slice(),
        ),
        (
            2594,
            false,
            include_bytes!("fixtures/older-mouse-stock-2594.synapse4").as_slice(),
        ),
        (
            45061,
            false,
            include_bytes!("fixtures/older-mouse-stock-45061.synapse4").as_slice(),
        ),
        (
            45063,
            false,
            include_bytes!("fixtures/older-mouse-stock-45063.synapse4").as_slice(),
        ),
        (
            45066,
            false,
            include_bytes!("fixtures/older-mouse-stock-45066.synapse4").as_slice(),
        ),
        (
            89,
            false,
            include_bytes!("fixtures/older-mouse-stock-89.synapse4").as_slice(),
        ),
        (
            98,
            false,
            include_bytes!("fixtures/older-mouse-stock-98.synapse4").as_slice(),
        ),
    ] {
        let file = Synapse4File::from_bytes(bytes).unwrap();
        assert_eq!(file.product_id, product);
        let original = if hyperspeed {
            file.draft_hyperspeed_mouse_profile(0).unwrap().bundle
        } else {
            file.draft_legacy_pro_mouse_profile(0).unwrap().bundle
        };
        let stock = ProfileBundle::mouse_default_profile("Local defaults".into(), product).unwrap();
        stock.validate().unwrap();
        let (&before, original_mouse) = original.profile.imported_mice.first_key_value().unwrap();
        let (&after, stock_mouse) = stock.profile.imported_mice.first_key_value().unwrap();
        assert_ne!(before, after);
        assert_eq!(stock_mouse, original_mouse, "product {product}");
        assert_eq!(
            stock
                .profile
                .mouse_keys
                .get(&after)
                .map(Vec::as_slice)
                .unwrap_or_default(),
            original
                .profile
                .mouse_keys
                .get(&before)
                .map(Vec::as_slice)
                .unwrap_or_default()
        );
        assert_eq!(
            stock
                .profile
                .mouse_buttons
                .get(&after)
                .map(Vec::as_slice)
                .unwrap_or_default(),
            original
                .profile
                .mouse_buttons
                .get(&before)
                .map(Vec::as_slice)
                .unwrap_or_default()
        );
        assert_eq!(
            stock
                .profile
                .mouse_layer_triggers
                .get(&after)
                .map(Vec::as_slice)
                .unwrap_or_default(),
            original
                .profile
                .mouse_layer_triggers
                .get(&before)
                .map(Vec::as_slice)
                .unwrap_or_default()
        );
        assert!(
            stock.profile.devices.is_empty()
                && stock.macros.is_empty()
                && stock_mouse.target.is_none()
        );
    }
    assert!(ProfileBundle::mouse_default_profile("Unknown".into(), 65535).is_none());
    assert_ne!(
        ProfileBundle::measured_mouse_stock_label(70),
        ProfileBundle::measured_mouse_stock_label(108)
    );
}

#[test]
fn recovered_usb_mouse_products_select_exact_stock_identities() {
    use std::collections::BTreeSet;
    let mut matched = BTreeSet::new();
    let mut raw_count = 0;
    for row in include_str!("../../../docs/research/usb-catalogue-identities.csv")
        .lines()
        .skip(1)
    {
        let mut fields = row.split(',');
        let raw: u16 = fields.next().unwrap().parse().unwrap();
        let canonical: u32 = fields.next().unwrap().parse().unwrap();
        if let Some((product, name)) = ProfileBundle::mouse_stock_for_usb(0x1532, raw) {
            assert_eq!(product, canonical);
            let stock = match product {
                153 => ProfileBundle::basilisk_v3_default_profile("Expected".into()),
                175 => ProfileBundle::cobra_pro_default_profile("Expected".into()),
                182 => ProfileBundle::deathadder_v3_pro_default_profile("Expected".into()),
                194 => {
                    ProfileBundle::deathadder_v3_pro_hyperpolling_default_profile("Expected".into())
                }
                _ => ProfileBundle::mouse_default_profile("Expected".into(), product).unwrap(),
            };
            let mouse = stock.profile.imported_mice.values().next().unwrap();
            assert_eq!(mouse.model, name);
            assert!(mouse.matches_stock_product(product));
            assert!(mouse.target.is_none());
            matched.insert(product);
            raw_count += 1;
        }
        assert!(ProfileBundle::mouse_stock_for_usb(0x046d, raw).is_none());
    }
    assert_eq!(matched.len(), 70);
    assert_eq!(raw_count, 98);
    for raw in [0x008a, 0x008f, 0x0090, 0xffff] {
        assert!(ProfileBundle::mouse_stock_for_usb(0x1532, raw).is_none());
    }
    let distinct = ProfileBundle::mouse_default_profile("Mamba".into(), 70).unwrap();
    let mouse = distinct.profile.imported_mice.values().next().unwrap();
    assert!(!mouse.matches_stock_product(108));
    let orochi = ProfileBundle::mouse_default_profile("Orochi".into(), 148).unwrap();
    let mouse = orochi.profile.imported_mice.values().next().unwrap();
    assert!(mouse.matches_stock_product(224));
}
