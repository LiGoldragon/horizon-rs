//! A generated value survives the rkyv archive, with or without `datom`.
use horizon_lib::*;

#[test]
fn hardware_round_trips_through_the_rkyv_archive() {
    let hardware = Hardware {
        hardware_part_vector: vec![HardwarePart("fixture-part".into())],
        processor_family_option: Some(ProcessorFamily("Intel".into())),
        integer: 16,
        model_name_option: Some(ModelName("ThinkPadT14Gen5Intel".to_owned())),
        first_integer_option: Some(12),
        second_integer_option: None,
        location_option: Some(Location("home-lab".to_owned())),
    };
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&hardware).expect("archive");
    let restored = rkyv::from_bytes::<Hardware, rkyv::rancor::Error>(&bytes).expect("read back");
    assert_eq!(restored, hardware);
}

#[test]
fn user_pub_key_capabilities_round_trip_through_the_rkyv_archive() {
    let key = UserPubKey {
        node_name: NodeName("zeus".to_owned()),
        ssh_pub_key: SshPubKey("AAAAuser".to_owned()),
        keygrip: Keygrip("keygrip".to_owned()),
        user_capability_vector: vec![
            UserCapability::AgentStack,
            UserCapability::CodexCandidate,
            UserCapability::StableCodex,
        ],
    };
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&key).expect("archive");
    let restored = rkyv::from_bytes::<UserPubKey, rkyv::rancor::Error>(&bytes).expect("read back");
    assert_eq!(restored, key);
}

#[test]
fn open_code_testing_owner_round_trips_through_the_rkyv_archive() {
    let capability = NodeCapability::OpenCodeTesting(UserName("li".to_owned()));
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&capability).expect("archive");
    let restored =
        rkyv::from_bytes::<NodeCapability, rkyv::rancor::Error>(&bytes).expect("read back");
    assert_eq!(restored, capability);
}

#[test]
fn git_server_capability_round_trips_through_the_rkyv_archive() {
    let capability = NodeCapability::GitServer(NoSettings {});
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&capability).expect("archive");
    let restored =
        rkyv::from_bytes::<NodeCapability, rkyv::rancor::Error>(&bytes).expect("read back");
    assert_eq!(restored, capability);
}

#[test]
fn wired_repair_capabilities_round_trip_without_enlarging_main_archive_layout() {
    assert_eq!(std::mem::size_of::<NodeCapability>(), 72);
    assert_eq!(std::mem::align_of::<NodeCapability>(), 8);
    assert_eq!(std::mem::size_of::<ArchivedNodeCapability>(), 26);
    assert_eq!(std::mem::align_of::<ArchivedNodeCapability>(), 1);

    for capability in [
        NodeCapability::RouterUsbParentPowerOn(vec![RouterUsbParentPowerIdentity {
            pci_controller_address: PciControllerAddress("0000:c7:00.0".to_owned()),
            integer: 2,
            usb_vendor_id: UsbVendorId("0b95".to_owned()),
            usb_product_id: UsbProductId("1790".to_owned()),
            usb_device_revision: UsbDeviceRevision("0200".to_owned()),
            usb_serial_number: UsbSerialNumber("00000000009525".to_owned()),
        }]),
        NodeCapability::PreferredWiredInternet(Interface("enp0s31f6".to_owned())),
    ] {
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&capability).expect("archive");
        let restored =
            rkyv::from_bytes::<NodeCapability, rkyv::rancor::Error>(&bytes).expect("read back");
        assert_eq!(restored, capability);
    }
}

#[test]
fn headroom_appends_to_the_existing_archived_capability_layout() {
    assert_eq!(std::mem::size_of::<ArchivedNodeCapability>(), 26);
    assert_eq!(std::mem::align_of::<ArchivedNodeCapability>(), 1);

    let capability = NodeCapability::Headroom(Headroom {
        low_watermark: LowWatermark(Gibibytes(8)),
        high_watermark: HighWatermark(Gibibytes(21)),
    });
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&capability).expect("archive Headroom");
    let restored =
        rkyv::from_bytes::<NodeCapability, rkyv::rancor::Error>(&bytes).expect("read Headroom");
    assert_eq!(restored, capability);
}

#[test]
fn memory_ceiling_battery_care_and_media_center_append_to_the_archived_capability_layout() {
    assert_eq!(std::mem::size_of::<ArchivedNodeCapability>(), 26);
    assert_eq!(std::mem::align_of::<ArchivedNodeCapability>(), 1);

    for capability in [
        NodeCapability::MemoryCeiling(MemoryCeiling {
            user_share: UserShare(Percent(60)),
            system_share: SystemShare(Percent(20)),
        }),
        NodeCapability::BatteryCare(BatteryCare {
            resume: Resume(Percent(75)),
            limit: Limit(Percent(80)),
            full_every: FullEvery(Days(30)),
        }),
        NodeCapability::MediaCenter(MediaCenter {
            media_center_startup: MediaCenterStartup::ByHand,
        }),
    ] {
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&capability).expect("archive");
        let restored =
            rkyv::from_bytes::<NodeCapability, rkyv::rancor::Error>(&bytes).expect("read back");
        assert_eq!(restored, capability);
    }
}

#[test]
fn nexus_development_round_trips_through_the_rkyv_archive() {
    let key = UserPubKey {
        node_name: NodeName("zeus".to_owned()),
        ssh_pub_key: SshPubKey("AAAAuser".to_owned()),
        keygrip: Keygrip("keygrip".to_owned()),
        user_capability_vector: vec![
            UserCapability::AgentStack,
            UserCapability::CodexCandidate,
            UserCapability::StableCodex,
            UserCapability::NexusDevelopment,
        ],
    };
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&key).expect("archive");
    let restored = rkyv::from_bytes::<UserPubKey, rkyv::rancor::Error>(&bytes).expect("read back");
    assert_eq!(restored, key);
}

#[test]
fn flow_heartbeat_round_trips_through_the_rkyv_archive() {
    let key = UserPubKey {
        node_name: NodeName("zeus".to_owned()),
        ssh_pub_key: SshPubKey("AAAAuser".to_owned()),
        keygrip: Keygrip("keygrip".to_owned()),
        user_capability_vector: vec![UserCapability::FlowHeartbeat],
    };
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&key).expect("archive");
    let restored = rkyv::from_bytes::<UserPubKey, rkyv::rancor::Error>(&bytes).expect("read back");
    assert_eq!(restored, key);
}

#[test]
fn the_uninstalled_hardware_previews_are_distinct_refusals_before_any_read() {
    use horizon_lib::artifacts::*;
    let bytes = b"not an archive to try reading under the new family";
    let convert = |writer| {
        let provenance = [ArtifactProvenance {
            writer: WriterRevision(writer),
            encoding: ArtifactEncoding::Rkyv,
            attested_bytes: bytes,
        }];
        HorizonArtifact {
            bytes,
            provenance: &provenance,
        }
        .convert(HardwareLibrary {
            model_identity_vector: vec![],
            hardware_rule_vector: vec![],
        })
    };
    assert!(matches!(
        convert(include_str!("../ethos/legacy/writer_025.revision")),
        Err(ConversionError::UnadoptedHardwarePreview025)
    ));
    assert!(matches!(
        convert(include_str!("../ethos/legacy/writer_026.revision")),
        Err(ConversionError::UnadoptedHardwarePreview026)
    ));
}
