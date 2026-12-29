use catplay_carplay::msg::InfoMessageResponse;
use catplay_plist::{Value, from_bytes, to_writer_binary};

// Re-encoded log dictionaries with synthetic IDs, HID descriptors and icon bytes.
const SENSUS: &[u8] = include_bytes!("fixtures/sensus.bplist");
const AURORA: &[u8] = include_bytes!("fixtures/aurora.bplist");

#[test]
fn sensus_string_flags() {
    let mut info: InfoMessageResponse = from_bytes(SENSUS).unwrap();
    info.apply_iap2_manufacturer("Different OEM");
    assert_eq!(info.manufacturer, "Volvo Car Corporation");
    assert!(*info.right_hand_drive && !*info.oem_icon_visible);
    assert_eq!(info.displays[0].height_pixels, 480);
}

#[test]
fn aurora_bool_flags_and_display() {
    let mut info: InfoMessageResponse = from_bytes(AURORA).unwrap();
    assert!(info.manufacturer.is_empty());
    assert!(*info.right_hand_drive && *info.oem_icon_visible);
    info.apply_iap2_manufacturer("Test OEM");
    let mut wire = Vec::new();
    to_writer_binary(&mut wire, &info).unwrap();
    let forwarded: InfoMessageResponse = from_bytes(&wire).unwrap();
    assert_eq!(forwarded.manufacturer, "Test OEM");
    assert_eq!(forwarded.hid_devices, info.hid_devices);
    assert_eq!(forwarded.displays, info.displays);
    let display = &info.displays[0];
    assert_eq!((display.width_pixels, display.height_pixels), (748, 856));
    assert_eq!(display.view_areas.as_ref().unwrap()[1].height_pixels, 626);
    assert_eq!(display.adjacent_view_areas.as_deref(), Some([1].as_slice()));
    let stream = &display.initial_video_streams.as_ref().unwrap()[0];
    assert_eq!(stream.get("uuid"), Some(&Value::from(display.uuid.clone())));
    assert_eq!(stream.get("zIndex"), Some(&Value::from(0u64)));
    assert_eq!(info.hid_devices.len(), 3);
    assert_eq!(info.hid_devices[0].display_uuid, display.uuid);
}

#[test]
fn invalid_required_model_is_rejected() {
    let Value::Dictionary(mut fields) = from_bytes(SENSUS).unwrap() else {
        panic!()
    };
    fields.insert("model".into(), Value::from(true));
    let mut wire = Vec::new();
    to_writer_binary(&mut wire, &Value::Dictionary(fields)).unwrap();
    assert!(from_bytes::<InfoMessageResponse>(&wire).is_err());
}
