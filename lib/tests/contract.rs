use datom_codec::{Datomizable, Decimal};
use horizon_lib::*;
use protos::{Compactable, Protosizable};

fn decimal(value: f64) -> Decimal {
    Decimal::try_from(value).expect("a finite literal is a decimal")
}
/// A text a fixture writes once and reads as whichever scalar head its
/// position holds.
trait Texting {
    fn texting(value: &str) -> Self;
}
impl Texting for String {
    fn texting(value: &str) -> Self {
        value.to_owned()
    }
}
macro_rules! texting {
    ($($head:ident),+ $(,)?) => {$(
        impl Texting for $head {
            fn texting(value: &str) -> Self {
                $head(value.to_owned())
            }
        }
    )+};
}
texting!(
    NodeName,
    ClusterName,
    UserName,
    DomainName,
    ModelName,
    Location,
    Interface,
    WirelessNetworkName,
    CountryCode,
    Ipv4Cidr,
    PciControllerAddress,
    UsbVendorId,
    UsbProductId,
    UsbDeviceRevision,
    UsbSerialNumber,
    SecretName,
    CertificateAuthority,
    GithubId,
    Keygrip,
    DevicePath,
    MountPath,
    SshPubKey,
    NixPubKey,
    WireguardPubKey,
    YggPubKey,
    YggAddress,
    YggSubnet,
    LinkLocalIp,
    NodeIp,
    TapSubnet,
    SiteSource,
    ServedDomain,
    Tree,
);
impl Texting for Master {
    fn texting(value: &str) -> Self {
        Master(NodeName::texting(value))
    }
}
impl Texting for Replica {
    fn texting(value: &str) -> Self {
        Replica(NodeName::texting(value))
    }
}
fn text<Value: Texting>(value: &str) -> Value {
    Value::texting(value)
}
fn encode(value: &HorizonDefinition) -> String {
    value.datomize(vec![]).protosize().compact()
}
fn hardware() -> Hardware {
    Hardware {
        integer: 16,
        model_name_option: Some(text("ThinkPadT14Gen5Intel")),
        first_integer_option: Some(12),
        second_integer_option: Some(32),
        location_option: Some(text("home-lab")),
    }
}
fn metal() -> MachineDefinition {
    MachineDefinition::Metal(Metal_Data {
        architecture: Architecture::X86_64,
        hardware: hardware(),
    })
}
fn keys() -> NodeKeys {
    NodeKeys {
        ssh_pub_key: text("ssh-ed25519 AAAAfixture"),
        nix_pub_key_option: Some(text("cache-key:fixture")),
        yggdrasil_key_option: Some(YggdrasilKey {
            ygg_pub_key: text("ygg-key"),
            ygg_address: text("200:1::1"),
            ygg_subnet: text("200:1::/64"),
        }),
    }
}
fn node(
    name: &str,
    variant: NodeVariant,
    machine: MachineDefinition,
    capabilities: Vec<NodeCapability>,
) -> NodeDefinition {
    let network = NodeNetwork {
        link_local_ip_vector: vec![text("fe80::1")],
        node_ip_option: Some(text("10.18.0.2")),
        wireguard_pub_key_option: Some(text("wireguard-key")),
        wireguard_proxy_vector: vec![WireguardProxy {
            wireguard_pub_key: text("proxy-key"),
            string: text("vpn.example:51820"),
            node_ip: text("10.0.0.2"),
        }],
        router_interfaces_option: Some(RouterInterfaces {
            first_interface: text("wan0"),
            second_interface: text("wlan0"),
            wlan_band: WlanBand::FiveG,
            integer: 36,
            wlan_standard: WlanStandard::Wifi6,
            secret_reference_option: Some(SecretReference {
                secret_name: text("router-wifi"),
            }),
            backup_wireless_option: Some(BackupWireless {
                interface: text("wlan1"),
                wireless_network_name: text("backup"),
                wlan_band: WlanBand::TwoG,
                integer: 1,
                wlan_standard: WlanStandard::Wifi4,
                secret_reference: SecretReference {
                    secret_name: text("backup-wifi"),
                },
            }),
            country_code: text("MX"),
        }),
    };
    NodeDefinition {
        node_name: text(name),
        node_variant: variant,
        first_magnitude: Magnitude::Max,
        second_magnitude: Magnitude::Max,
        machine_definition: machine,
        node_environment: NodeEnvironment {
            keyboard: Keyboard::Colemak,
            compressed_swap_option: Some(CompressedSwap { integer: 20 }),
        },
        node_network: network,
        node_keys: keys(),
        boolean_option: Some(true),
        capabilities: Capabilities(capabilities),
        fixed_location_option: None,
    }
}
fn graphical_live() -> NodeDefinition {
    node(
        "live-install",
        NodeVariant::Live(LiveDefinition {}),
        metal(),
        vec![
            NodeCapability::Graphical(NoSettings {}),
            NodeCapability::Center(NoSettings {}),
            NodeCapability::LargeAi(NoSettings {}),
            NodeCapability::OpenCodeTesting(text("li")),
        ],
    )
}
fn minimal_live() -> NodeDefinition {
    NodeDefinition {
        node_name: text("live-install-minimal"),
        node_variant: NodeVariant::Live(LiveDefinition {}),
        first_magnitude: Magnitude::Min,
        second_magnitude: Magnitude::Min,
        machine_definition: metal(),
        node_environment: NodeEnvironment {
            keyboard: Keyboard::Qwerty,
            compressed_swap_option: None,
        },
        node_network: NodeNetwork {
            link_local_ip_vector: vec![],
            node_ip_option: None,
            wireguard_pub_key_option: None,
            wireguard_proxy_vector: vec![],
            router_interfaces_option: None,
        },
        node_keys: keys(),
        boolean_option: Some(true),
        capabilities: Capabilities(vec![]),
        fixed_location_option: None,
    }
}
fn installation() -> NodeDefinition {
    node(
        "zeus",
        NodeVariant::Installation(Installation {
            bootloader: Bootloader::Uefi,
            disk_layout_vector: vec![DiskLayout {
                device_path: text("/dev/nvme0n1p1"),
                mount_path: text("/"),
                fs_type: FsType::Btrfs,
                string_vector: vec![text("compress=zstd")],
            }],
            swap_device_vector: vec![SwapDevice {
                device_path: text("/swapfile"),
                integer_option: Some(4096),
            }],
        }),
        metal(),
        vec![
            NodeCapability::Router(NoSettings {}),
            NodeCapability::NixBuilder(Some(6)),
            NodeCapability::VmHost(VmHost_Data {
                tap_subnet: text("169.254.100.0/22"),
                kvm_availability: KvmAvailability::Available,
                integer_option: Some(4),
            }),
            NodeCapability::VmTesting(VmTesting_Data {
                boolean: true,
                string: text("Spice"),
                string_option: Some(text("1002:73bf")),
            }),
            NodeCapability::WebHost(vec![HostedSite {
                served_domain: text("example.com"),
                site_source: text("github:org/site/rev"),
                site_renderer: SiteRenderer::MarkdownStatic,
            }]),
        ],
    )
}
fn local_vm() -> NodeDefinition {
    node(
        "mercury",
        NodeVariant::Live(LiveDefinition {}),
        MachineDefinition::VirtualMachine(VirtualMachine_Data {
            virtual_machine_host: VirtualMachineHost::Cluster(Cluster_Data {
                node_name: text("zeus"),
                node_name_vector: vec![],
                user_name_option: Some(text("li")),
                architecture_option: None,
            }),
            hardware: hardware(),
            integer_option: Some(30),
        }),
        vec![NodeCapability::TestVm(NoSettings {})],
    )
}
fn external_vm() -> NodeDefinition {
    node(
        "doris",
        NodeVariant::Live(LiveDefinition {}),
        MachineDefinition::VirtualMachine(VirtualMachine_Data {
            virtual_machine_host: VirtualMachineHost::External(External_Data {
                string: text("digitalocean-fra1"),
                architecture: Architecture::X86_64,
            }),
            hardware: hardware(),
            integer_option: Some(40),
        }),
        vec![NodeCapability::CloudNode(NoSettings {})],
    )
}

fn definition(selected: Vec<String>, local_nodes: Vec<NodeDefinition>) -> HorizonDefinition {
    HorizonDefinition {
        horizon_configuration: HorizonConfiguration {
            generic_nodes: GenericNodes(vec![graphical_live(), minimal_live()]),
            domain_configuration: DomainConfiguration {
                string: text("criome"),
                domain_name_vector: vec![text("goldragon.criome.net")],
            },
            media_center_configuration_option: None,
            home_root_option: None,
        },
        cluster_definition: ClusterDefinition {
            cluster_name: text("goldragon"),
            cluster_nodes: ClusterNodes(local_nodes),
            generic_node_names: GenericNodeNames(selected.into_iter().map(NodeName).collect()),
            users: Users(vec![UserDefinition {
                user_name: text("li"),
                user_role: UserRole::Code,
                magnitude: Magnitude::Max,
                keyboard: Keyboard::Colemak,
                style: Style::Emacs,
                github_id_option: Some(text("li")),
                boolean_option: Some(true),
                user_pub_key_vector: vec![UserPubKey {
                    node_name: text("zeus"),
                    ssh_pub_key: text("AAAAuser"),
                    keygrip: text("keygrip"),
                    user_capability_vector: Vec::new(),
                }],
                editor_option: Some(Editor::Emacs),
                text_size_option: Some(TextSize::Large),
                synchronization_vector: vec![],
                microphone_volume_setters: MicrophoneVolumeSetters(vec![]),
                local_mounts: LocalMounts(vec![]),
            }]),
            domains: Domains(vec![DomainDefinition {
                domain_name: text("goldragon.criome.net"),
                domain_provider: DomainProvider::Cloudflare,
            }]),
            cluster_trust: ClusterTrust {
                magnitude: Magnitude::Max,
                cluster_trust_entry_vector: vec![ClusterTrustEntry {
                    cluster_name: text("sibling"),
                    magnitude: Magnitude::Medium,
                }],
                node_trust_entry_vector: vec![NodeTrustEntry {
                    node_name: text("zeus"),
                    magnitude: Magnitude::Max,
                }],
                user_trust_entry_vector: vec![UserTrustEntry {
                    user_name: text("li"),
                    magnitude: Magnitude::Max,
                }],
            },
            home_root_option: None,
        },
    }
}

#[test]
fn complete_production_shape_round_trips_and_projects_both_selected_live_installers() {
    let definition = definition(
        vec![text("live-install"), text("live-install-minimal")],
        vec![installation(), local_vm(), external_vm()],
    );
    let encoded = encode(&definition);
    let decoded = HorizonDefinition::decode(encoded.as_ref()).expect("complete definition decodes");
    assert_eq!(encode(&decoded), encoded);

    let graphical = decoded
        .project("live-install")
        .expect("graphical selected generic projects");
    assert!(graphical.node.is_live);
    assert!(graphical.node.installation_disks.is_empty());
    assert_eq!(graphical.node.keyboard, "Colemak");
    assert_eq!(graphical.node.compressed_swap_memory_percent, Some(20));
    assert_eq!(
        graphical.node.criome_domain_name,
        "live-install.goldragon.criome"
    );
    assert_eq!(graphical.node.system, "x86_64-linux");
    assert!(graphical.node.behaves_as.center);
    // The fixture's router is a receiver but not a center: it is no longer
    // eligible as a build destination.
    assert!(graphical.node.builder_configs.is_empty());
    assert_eq!(
        graphical.node.admin_ssh_public_keys,
        ["ssh-ed25519 AAAAuser"]
    );
    assert!(matches!(
        graphical.node.capabilities.as_slice(),
        [
            Capability::Graphical,
            Capability::Center,
            Capability::LargeAi,
            Capability::OpenCodeTesting { owner }
        ] if owner == "li"
    ));
    assert_eq!(
        graphical.ex_nodes["zeus"]
            .installation
            .as_ref()
            .expect("installation")
            .disks[0]
            .options,
        ["compress=zstd"]
    );
    assert!(
        matches!(graphical.ex_nodes["zeus"].capabilities[2], Capability::VmHost { ref kvm, .. } if kvm == "Available")
    );
    assert!(matches!(
        graphical.ex_nodes["zeus"].capabilities[3],
        Capability::VmTesting {
            gpu_passthrough: true,
            ref display,
            gpu: Some(ref gpu),
        } if display == "Spice" && gpu == "1002:73bf"
    ));
    assert!(matches!(
        graphical.ex_nodes["mercury"].capabilities.as_slice(),
        [Capability::TestVm]
    ));
    assert_eq!(
        graphical.ex_nodes["zeus"]
            .network
            .router_interfaces
            .as_ref()
            .expect("router")
            .backup_wireless
            .as_ref()
            .expect("backup")
            .network_name,
        "backup"
    );
    assert_eq!(graphical.users[0].public_keys[0].keygrip, "keygrip");
    assert_eq!(graphical.users[0].email_address, "li@goldragon.criome.net");
    assert_eq!(graphical.users[0].preferred_editor, "Emacs");
    assert_eq!(graphical.domains[0].provider, "Cloudflare");
    assert_eq!(graphical.trust.nodes[0].name, "zeus");
    assert_eq!(
        graphical.ex_nodes["mercury"].machine.host.as_deref(),
        Some("zeus")
    );
    assert_eq!(graphical.ex_nodes["mercury"].machine.architecture, "x86_64");
    assert_eq!(graphical.ex_nodes["doris"].machine.kind, "VirtualMachine");
    assert_eq!(
        graphical.ex_nodes["doris"].machine.host.as_deref(),
        Some("digitalocean-fra1")
    );

    let minimal = decoded
        .project("live-install-minimal")
        .expect("minimal selected generic projects");
    assert!(minimal.node.is_live);
    assert_eq!(minimal.node.keyboard, "Qwerty");
    assert!(minimal.node.capabilities.is_empty());
}

#[test]
fn frozen_datom_with_a_motherboard_preserves_the_hardware_positions() {
    use horizon_lib::artifacts::{
        ArtifactEncoding, ArtifactProvenance, ConvertingHorizonArtifact, HorizonArtifact,
        WriterRevision,
    };

    // Synthetic frozen artifacts keep their six-position Hardware record,
    // including the motherboard that 0.24 removes. The other positions prove
    // conversion drops that one position rather than shifting its peers.
    let mut source = definition(Vec::new(), vec![installation()]);
    source.horizon_configuration.generic_nodes.0.clear();
    source.cluster_definition.users.0.clear();
    let current = encode(&source);
    let frozen_configuration = "{ [] { criome [ goldragon.criome.net ] } }";
    let current_configuration = "{ [] { criome [ goldragon.criome.net ] } None None }";
    let without_motherboard = "{ 16 Some.ThinkPadT14Gen5Intel Some.12 Some.32 Some.home-lab }";
    assert!(current.contains(current_configuration), "{current}");
    assert!(current.contains(without_motherboard), "{current}");
    for (revision, motherboard) in [
        (
            include_str!("../ethos/legacy/writer_019.revision"),
            "Ondyfaind",
        ),
        (
            include_str!("../ethos/legacy/writer_020.revision"),
            "Undefined",
        ),
    ] {
        let with_motherboard = format!(
            "{{ 16 Some.ThinkPadT14Gen5Intel Some.{motherboard} Some.12 Some.32 Some.home-lab }}"
        );
        let frozen_cluster = current
            .strip_suffix(" None } }")
            .expect("the current cluster has its trailing HomeRoot");
        let frozen = format!("{frozen_cluster} }} }}")
            .replacen(current_configuration, frozen_configuration, 1)
            .replacen(without_motherboard, &with_motherboard, 1);
        let provenance = [ArtifactProvenance {
            writer: WriterRevision(revision),
            encoding: ArtifactEncoding::Datom,
            attested_bytes: frozen.as_bytes(),
        }];
        let converted = HorizonArtifact {
            bytes: frozen.as_bytes(),
            provenance: &provenance,
        }
        .convert()
        .expect("the frozen artifact converts");
        assert_eq!(
            converted.horizon_configuration,
            source.horizon_configuration
        );
        let projected = converted
            .project("zeus")
            .expect("the converted node projects");
        assert_eq!(projected.node.machine.hardware.cores, 16);
        assert_eq!(
            projected.node.machine.hardware.model.as_deref(),
            Some("ThinkPadT14Gen5Intel")
        );
        // The projected field stays for the JSON's shape, and is always null.
        assert!(projected.node.machine.hardware.motherboard.is_none());
        assert_eq!(projected.node.machine.hardware.chip_generation, Some(12));
        assert_eq!(projected.node.machine.hardware.ram_gib, Some(32));
        assert_eq!(
            projected.node.machine.hardware.location.as_deref(),
            Some("home-lab")
        );
    }
}

#[test]
fn user_capabilities_project_for_the_viewpoint_node_only() {
    let mut definition = definition(Vec::new(), vec![installation(), local_vm()]);
    definition.cluster_definition.users.0[0].user_pub_key_vector = vec![
        UserPubKey {
            node_name: text("zeus"),
            ssh_pub_key: text("AAAAuser"),
            keygrip: text("keygrip"),
            user_capability_vector: vec![UserCapability::AgentStack],
        },
        UserPubKey {
            node_name: text("mercury"),
            ssh_pub_key: text("AAAAother"),
            keygrip: text("other-keygrip"),
            user_capability_vector: vec![UserCapability::CodexCandidate],
        },
    ];
    let encoded = encode(&definition);
    let decoded = HorizonDefinition::decode(encoded.as_ref()).expect("capabilities decode");
    assert_eq!(encode(&decoded), encoded);

    let zeus = decoded.project("zeus").expect("zeus projects");
    let user = serde_json::to_value(&zeus.users[0]).expect("user serializes");
    assert_eq!(user["capabilities"], serde_json::json!(["AgentStack"]));
    assert_eq!(
        user["publicKeys"][0]["capabilities"],
        serde_json::json!(["AgentStack"])
    );
    assert_eq!(
        user["publicKeys"][1]["capabilities"],
        serde_json::json!(["CodexCandidate"])
    );

    let three_positions = encoded.replace("other-keygrip [ CodexCandidate ] }", "other-keygrip }");
    assert_ne!(three_positions, encoded);
    assert!(HorizonDefinition::decode(three_positions.as_ref()).is_err());

    let mut unlisted = definition.clone();
    unlisted.cluster_definition.users.0[0]
        .user_pub_key_vector
        .remove(0);
    let zeus = unlisted
        .project("zeus")
        .expect("zeus projects without an entry");
    assert!(!zeus.users[0].has_public_key);
    assert!(zeus.users[0].capabilities.is_empty());
    assert_eq!(
        zeus.users[0].public_keys[0].capabilities,
        ["CodexCandidate"]
    );
}

#[test]
fn open_code_testing_owner_and_stable_codex_project_for_nix() {
    let mut zeus = installation();
    zeus.capabilities
        .0
        .push(NodeCapability::OpenCodeTesting(text("li")));
    let mut definition = definition(Vec::new(), vec![zeus, local_vm()]);
    definition.cluster_definition.users.0[0].user_pub_key_vector[0].user_capability_vector =
        vec![UserCapability::StableCodex];
    let encoded = encode(&definition);
    assert!(encoded.contains("OpenCodeTesting.li"), "{encoded}");
    assert!(encoded.contains("[ StableCodex ]"), "{encoded}");
    let decoded = HorizonDefinition::decode(encoded.as_ref()).expect("owner decodes");
    assert_eq!(encode(&decoded), encoded);

    let no_owner = encoded.replace("OpenCodeTesting.li", "OpenCodeTesting.{}");
    assert_ne!(no_owner, encoded);
    assert!(HorizonDefinition::decode(no_owner.as_ref()).is_err());

    let horizon = decoded.project("zeus").expect("zeus projects");
    let server = horizon
        .node
        .capabilities
        .iter()
        .find(|capability| matches!(capability, Capability::OpenCodeTesting { .. }))
        .expect("OpenCode testing capability");
    assert_eq!(
        serde_json::to_value(server).expect("capability serializes"),
        serde_json::json!({ "kind": "openCodeTesting", "owner": "li" })
    );
    let user = serde_json::to_value(&horizon.users[0]).expect("user serializes");
    assert_eq!(user["capabilities"], serde_json::json!(["StableCodex"]));
    assert_eq!(
        user["publicKeys"][0]["capabilities"],
        serde_json::json!(["StableCodex"])
    );
}

#[test]
fn unselected_catalogue_node_is_not_cluster_membership() {
    let definition = definition(Vec::new(), vec![installation()]);
    assert!(
        matches!(definition.project("live-install"), Err(Error::UnknownNode(name)) if name == "live-install")
    );
}

#[test]
fn local_and_selected_generic_name_collision_is_refused() {
    let definition = definition(vec![text("live-install")], vec![graphical_live()]);
    assert!(
        matches!(definition.resolve(), Err(Error::NodeCollision(name)) if name == "live-install")
    );
}

#[test]
fn local_vm_requires_an_existing_cluster_host() {
    let mut vm = local_vm();
    vm.machine_definition = MachineDefinition::VirtualMachine(VirtualMachine_Data {
        virtual_machine_host: VirtualMachineHost::Cluster(Cluster_Data {
            node_name: text("missing"),
            node_name_vector: Vec::new(),
            user_name_option: None,
            architecture_option: None,
        }),
        hardware: hardware(),
        integer_option: Some(30),
    });
    let definition = definition(vec![text("live-install")], vec![installation(), vm]);
    assert!(
        matches!(definition.resolve(), Err(Error::UnknownVmHost { node, host }) if node == "mercury" && host == "missing")
    );
}

#[test]
fn domain_and_github_defaults_follow_the_selected_cluster() {
    let mut definition = definition(vec![text("live-install")], vec![installation()]);
    definition
        .horizon_configuration
        .domain_configuration
        .domain_name_vector
        .clear();
    definition.cluster_definition.users.0[0].github_id_option = None;
    let horizon = definition
        .project("live-install")
        .expect("defaults project");
    assert_eq!(horizon.users[0].email_address, "li@goldragon.criome.net");
    assert_eq!(horizon.users[0].github_id.as_deref(), Some("li"));
}

#[test]
fn fixed_location_projects_without_changing_hardware_location() {
    let mut installation = installation();
    installation.fixed_location_option = Some(FixedLocation {
        first_decimal: decimal(16.736944),
        second_decimal: decimal(-92.6375),
        third_decimal: decimal(2121.0),
        fourth_decimal: decimal(1000.0),
    });
    let definition = definition(Vec::new(), vec![installation]);
    let encoded = encode(&definition);
    let decoded = HorizonDefinition::decode(encoded.as_ref()).expect("fixed location decodes");
    let horizon = decoded.project("zeus").expect("fixed location projects");

    assert_eq!(
        horizon.node.fixed_location,
        Some(FixedLocationView {
            latitude: 16.736944,
            longitude: -92.6375,
            altitude: 2121.0,
            accuracy: 1000.0,
        })
    );
    assert_eq!(
        horizon.node.machine.hardware.location.as_deref(),
        Some("home-lab")
    );
}

#[test]
fn ipv6_node_ip_round_trips() {
    let mut definition = definition(Vec::new(), vec![installation()]);
    definition.cluster_definition.cluster_nodes.0[0]
        .node_network
        .node_ip_option = Some(text("5::7/128"));
    let encoded = encode(&definition);
    let decoded = HorizonDefinition::decode(encoded.as_ref()).expect("IPv6 node IP decodes");
    assert_eq!(encode(&decoded), encoded);
}

#[test]
fn local_vm_architecture_inference_is_single_hop() {
    let mut chained = local_vm();
    chained.node_name = text("chained");
    chained.machine_definition = MachineDefinition::VirtualMachine(VirtualMachine_Data {
        virtual_machine_host: VirtualMachineHost::Cluster(Cluster_Data {
            node_name: text("mercury"),
            node_name_vector: Vec::new(),
            user_name_option: None,
            architecture_option: None,
        }),
        hardware: hardware(),
        integer_option: Some(30),
    });
    let definition = definition(
        vec![text("live-install")],
        vec![installation(), local_vm(), chained],
    );
    assert!(
        matches!(definition.resolve(), Err(Error::VmHostArchitecture { node }) if node == "chained")
    );
}

#[test]
fn tailnet_roles_carry_trust_anchor_and_secret_references_to_every_member() {
    let mut controller = installation();
    controller
        .capabilities
        .0
        .push(NodeCapability::TailnetClient(SecretReference {
            secret_name: text("tailnetPreauthKeyZeus"),
        }));
    controller
        .capabilities
        .0
        .push(NodeCapability::TailnetController(TailnetController_Data {
            certificate_authority_option: Some(text("MIIBfixtureCertificateAuthority==")),
            tls_certificate_reference: TlsCertificateReference {
                secret_name: text("headscaleTlsCertificate"),
            },
            tls_key_reference: TlsKeyReference {
                secret_name: text("headscaleTlsKey"),
            },
        }));
    let mut client = local_vm();
    client
        .capabilities
        .0
        .push(NodeCapability::TailnetClient(SecretReference {
            secret_name: text("tailnetPreauthKeyMercury"),
        }));
    let definition = definition(Vec::new(), vec![controller, client]);
    let encoded = encode(&definition);
    assert!(encoded.contains("TailnetClient.{ tailnetPreauthKeyMercury }"));
    assert!(encoded.contains(
        "TailnetController.{ Some.MIIBfixtureCertificateAuthority== { headscaleTlsCertificate } { headscaleTlsKey } }"
    ));
    let decoded = HorizonDefinition::decode(encoded.as_ref()).expect("tailnet roles decode");
    assert_eq!(encode(&decoded), encoded);

    let horizon = decoded.project("mercury").expect("tailnet client projects");
    assert!(matches!(
        horizon.node.capabilities.as_slice(),
        [Capability::TestVm, Capability::TailnetClient { preauth_key_reference }]
            if preauth_key_reference == "tailnetPreauthKeyMercury"
    ));
    let controller_view = horizon.ex_nodes["zeus"]
        .capabilities
        .iter()
        .find(|capability| matches!(capability, Capability::TailnetController { .. }))
        .expect("the client sees the controller");
    assert_eq!(
        controller_view,
        &Capability::TailnetController {
            certificate_authority: Some(text("MIIBfixtureCertificateAuthority==")),
            tls_certificate_reference: text("headscaleTlsCertificate"),
            tls_key_reference: text("headscaleTlsKey"),
        }
    );
    assert_eq!(
        horizon.ex_nodes["zeus"].criome_domain_name,
        "zeus.goldragon.criome"
    );

    let json = serde_json::to_value(controller_view).expect("capability serializes");
    assert_eq!(
        json,
        serde_json::json!({
            "kind": "tailnetController",
            "certificateAuthority": "MIIBfixtureCertificateAuthority==",
            "tlsCertificateReference": "headscaleTlsCertificate",
            "tlsKeyReference": "headscaleTlsKey",
        })
    );
    let client_json =
        serde_json::to_value(&horizon.node.capabilities[1]).expect("capability serializes");
    assert_eq!(
        client_json,
        serde_json::json!({
            "kind": "tailnetClient",
            "preauthKeyReference": "tailnetPreauthKeyMercury",
        })
    );
}

#[test]
fn router_country_and_usb_downlink_project_for_consumers() {
    let mut gateway = installation();
    gateway
        .capabilities
        .0
        .push(NodeCapability::UsbDownlink(UsbDownlink_Data {
            ipv4_cidr: text("10.44.0.0/24"),
        }));
    let definition = definition(Vec::new(), vec![gateway, local_vm()]);
    let encoded = encode(&definition);
    assert!(encoded.contains("UsbDownlink.{ 10.44.0.0/24 }"));
    assert!(encoded.contains("{ backup-wifi } } MX }"));
    let decoded = HorizonDefinition::decode(encoded.as_ref()).expect("router country decodes");
    assert_eq!(encode(&decoded), encoded);

    let horizon = decoded.project("zeus").expect("gateway projects");
    let router = horizon
        .node
        .network
        .router_interfaces
        .as_ref()
        .expect("router interfaces");
    assert_eq!(router.country, "MX");
    let router_json = serde_json::to_value(router).expect("router serializes");
    assert_eq!(router_json["country"], "MX");

    let downlink = horizon
        .node
        .capabilities
        .iter()
        .find(|capability| matches!(capability, Capability::UsbDownlink { .. }))
        .expect("downlink capability");
    assert_eq!(
        serde_json::to_value(downlink).expect("capability serializes"),
        serde_json::json!({ "kind": "usbDownlink", "ipv4Network": "10.44.0.0/24" })
    );
    assert!(
        horizon.ex_nodes["mercury"]
            .capabilities
            .iter()
            .all(|capability| !matches!(capability, Capability::UsbDownlink { .. }))
    );
}

fn router_usb_parent_power_identity() -> RouterUsbParentPowerIdentity {
    RouterUsbParentPowerIdentity {
        pci_controller_address: text("0000:c7:00.0"),
        integer: 2,
        usb_vendor_id: text("0b95"),
        usb_product_id: text("1790"),
        usb_device_revision: text("0200"),
        usb_serial_number: text("00000000009525"),
    }
}

#[test]
fn wired_repair_capabilities_round_trip_project_and_preserve_absence() {
    let mut router = installation();
    router.capabilities.0.extend([
        NodeCapability::RouterUsbParentPowerOn(vec![router_usb_parent_power_identity()]),
        NodeCapability::PreferredWiredInternet(text("enp0s31f6")),
    ]);
    let definition = definition(Vec::new(), vec![router, local_vm()]);
    let encoded = encode(&definition);
    assert!(
        encoded.contains(
            "RouterUsbParentPowerOn.[ { 0000:c7:00.0 2 0b95 1790 0200 00000000009525 } ]"
        )
    );
    assert!(encoded.contains("PreferredWiredInternet.enp0s31f6"));
    let decoded = HorizonDefinition::decode(encoded.as_ref()).expect("repair datom decodes");
    assert_eq!(encode(&decoded), encoded);

    let horizon = decoded
        .project("zeus")
        .expect("repair capabilities project");
    let usb = horizon
        .node
        .capabilities
        .iter()
        .find(|capability| matches!(capability, Capability::RouterUsbParentPowerOn { .. }))
        .expect("USB parent policy");
    assert_eq!(
        serde_json::to_value(usb).expect("USB policy serializes"),
        serde_json::json!({
            "kind": "routerUsbParentPowerOn",
            "devices": [{
                "pciControllerAddress": "0000:c7:00.0",
                "rootPort": 2,
                "usbVendorId": "0b95",
                "usbProductId": "1790",
                "usbDeviceRevision": "0200",
                "usbSerialNumber": "00000000009525",
            }]
        })
    );
    let wired = horizon
        .node
        .capabilities
        .iter()
        .find(|capability| matches!(capability, Capability::PreferredWiredInternet { .. }))
        .expect("wired preference");
    assert_eq!(
        serde_json::to_value(wired).expect("wired policy serializes"),
        serde_json::json!({ "kind": "preferredWiredInternet", "interface": "enp0s31f6" })
    );
    assert!(
        horizon.ex_nodes["mercury"]
            .capabilities
            .iter()
            .all(|capability| {
                !matches!(
                    capability,
                    Capability::RouterUsbParentPowerOn { .. }
                        | Capability::PreferredWiredInternet { .. }
                )
            })
    );
}

#[test]
fn wired_repair_capabilities_refuse_unscoped_or_unsafe_values() {
    let mut non_router = local_vm();
    non_router
        .capabilities
        .0
        .push(NodeCapability::RouterUsbParentPowerOn(vec![
            router_usb_parent_power_identity(),
        ]));
    assert!(matches!(
        definition(Vec::new(), vec![installation(), non_router]).project("zeus"),
        Err(Error::InvalidRouterUsbParentPowerOn { node }) if node == "mercury"
    ));

    for interface in ["", "../enp0s31f6", "interface-name-over-15", "wired name"] {
        let mut router = installation();
        router
            .capabilities
            .0
            .push(NodeCapability::PreferredWiredInternet(text(interface)));
        assert!(matches!(
            definition(Vec::new(), vec![router]).project("zeus"),
            Err(Error::InvalidPreferredWiredInternet { node }) if node == "zeus"
        ));
    }
}

#[test]
fn builder_destinations_require_both_center_and_receiver_qualification() {
    for (case, center, builder, online, trusted, keyed, expected) in [
        (
            "online edge with default slots",
            false,
            true,
            true,
            true,
            true,
            false,
        ),
        ("qualified center", true, true, true, true, true, true),
        ("offline center", true, true, false, true, true, false),
        ("untrusted center", true, true, true, false, true, false),
        (
            "center without cache key",
            true,
            true,
            true,
            true,
            false,
            false,
        ),
        (
            "center without builder capability",
            true,
            false,
            true,
            true,
            true,
            false,
        ),
    ] {
        let mut receiver = installation();
        receiver.capabilities = Capabilities(if center {
            vec![NodeCapability::Center(NoSettings {})]
        } else {
            vec![NodeCapability::Edge(NoSettings {})]
        });
        if builder {
            // None means default slots, not an absent builder capability.
            receiver
                .capabilities
                .0
                .push(NodeCapability::NixBuilder(None));
        }
        receiver.boolean_option = Some(online);
        if !keyed {
            receiver.node_keys.nix_pub_key_option = None;
        }
        let mut definition = definition(vec![text("live-install-minimal")], vec![receiver]);
        if !trusted {
            definition
                .cluster_definition
                .cluster_trust
                .node_trust_entry_vector[0]
                .magnitude = Magnitude::Min;
        }
        let receiver = definition.project("zeus").expect("receiver projects");
        assert_eq!(
            receiver.node.is_remote_nix_builder,
            builder && online && trusted && keyed,
            "{case}: existing receiver predicate"
        );
        let client = definition
            .project("live-install-minimal")
            .expect("client projects");
        assert_eq!(
            client.node.builder_configs.len(),
            usize::from(expected),
            "{case}"
        );
        if expected {
            assert_eq!(
                client.node.builder_configs[0].host_name, "zeus.goldragon.criome",
                "selection depends on capability, not a Prometheus hostname"
            );
            assert_eq!(client.node.builder_configs[0].max_jobs, 1);
        }
    }
}

#[test]
fn git_server_capability_names_the_cluster_git_domain_on_a_qualified_node() {
    for (case, capability, online, trusted, keyed, expected) in [
        ("qualified git server", true, true, true, true, true),
        ("offline git server", true, false, true, true, false),
        ("untrusted git server", true, true, false, true, false),
        (
            "git server without nix or yggdrasil keys",
            true,
            true,
            true,
            false,
            true,
        ),
        (
            "node without the capability",
            false,
            true,
            true,
            true,
            false,
        ),
    ] {
        let mut server = installation();
        if capability {
            server
                .capabilities
                .0
                .push(NodeCapability::GitServer(NoSettings {}));
        }
        server.boolean_option = Some(online);
        if !keyed {
            server.node_keys.nix_pub_key_option = None;
            server.node_keys.yggdrasil_key_option = None;
        }
        let mut definition = definition(vec![text("live-install-minimal")], vec![server]);
        if !trusted {
            definition
                .cluster_definition
                .cluster_trust
                .node_trust_entry_vector[0]
                .magnitude = Magnitude::Min;
        }
        let encoded = encode(&definition);
        assert_eq!(encoded.contains("GitServer.{}"), capability, "{case}");
        let decoded = HorizonDefinition::decode(encoded.as_ref()).expect("git server decodes");
        assert_eq!(encode(&decoded), encoded, "{case}");

        let horizon = decoded.project("zeus").expect("server projects");
        assert_eq!(horizon.node.is_git_server, expected, "{case}");
        assert_eq!(horizon.node.has_base_public_keys, keyed, "{case}");
        assert_eq!(
            horizon.node.git_server_domain.as_deref(),
            expected.then_some("git.goldragon.criome"),
            "{case}"
        );
        let node_json = serde_json::to_value(&horizon.node).expect("node serializes");
        assert_eq!(node_json["isGitServer"], expected, "{case}");
        assert_eq!(
            node_json["gitServerDomain"],
            if expected {
                serde_json::json!("git.goldragon.criome")
            } else {
                serde_json::Value::Null
            },
            "{case}"
        );

        let client = decoded
            .project("live-install-minimal")
            .expect("client projects");
        assert!(!client.node.is_git_server, "{case}");
        assert_eq!(client.node.git_server_domain, None, "{case}");
        if expected {
            assert_eq!(
                client.ex_nodes["zeus"].git_server_domain.as_deref(),
                Some("git.goldragon.criome"),
                "{case}: a peer sees the cluster git server"
            );
        }
        if capability {
            let projected = horizon
                .node
                .capabilities
                .iter()
                .find(|capability| matches!(capability, Capability::GitServer))
                .expect("git server capability");
            assert_eq!(
                serde_json::to_value(projected).expect("capability serializes"),
                serde_json::json!({ "kind": "gitServer" }),
                "{case}"
            );
        }
    }
}

#[test]
fn battery_policy_projects_and_preserves_absence() {
    let mut laptop = minimal_live();
    let name = laptop.node_name.0.clone();
    let absent = definition(vec![], vec![laptop.clone()])
        .project(&name)
        .unwrap();
    assert!(absent.node.battery_power_policy.is_none());
    laptop
        .capabilities
        .0
        .push(NodeCapability::BatteryPowerPolicy(BatteryPowerPolicy {
            low: Low(Percent(20)),
            critical: Critical(Percent(10)),
            action: Action(Percent(5)),
            critical_power_action: CriticalPowerAction::HybridSleep,
        }));
    let authored = definition(vec![], vec![laptop]);
    let encoded = encode(&authored);
    let decoded = HorizonDefinition::decode(&encoded).unwrap();
    let projected = decoded.project(&name).unwrap();
    let policy = serde_json::to_value(projected.node.battery_power_policy).unwrap();
    assert_eq!(
        policy,
        serde_json::json!({"low":20,"critical":10,"action":5,"criticalPowerAction":"HybridSleep"})
    );
}

#[test]
fn battery_policy_requires_one_strictly_descending_bounded_record() {
    for values in [
        [101, 10, 5],
        [20, 10, -1],
        [20, 20, 5],
        [20, 10, 10],
        [5, 10, 20],
    ] {
        let mut laptop = minimal_live();
        laptop
            .capabilities
            .0
            .push(NodeCapability::BatteryPowerPolicy(BatteryPowerPolicy {
                low: Low(Percent(values[0])),
                critical: Critical(Percent(values[1])),
                action: Action(Percent(values[2])),
                critical_power_action: CriticalPowerAction::HybridSleep,
            }));
        assert!(definition(vec![], vec![laptop]).resolve().is_err());
    }
    let mut laptop = minimal_live();
    let policy = NodeCapability::BatteryPowerPolicy(BatteryPowerPolicy {
        low: Low(Percent(20)),
        critical: Critical(Percent(10)),
        action: Action(Percent(5)),
        critical_power_action: CriticalPowerAction::HybridSleep,
    });
    laptop.capabilities = Capabilities(vec![policy.clone(), policy]);
    assert!(definition(vec![], vec![laptop]).resolve().is_err());
    let mut laptop = minimal_live();
    laptop
        .capabilities
        .0
        .push(NodeCapability::BatteryPowerPolicy(BatteryPowerPolicy {
            low: Low(Percent(100)),
            critical: Critical(Percent(1)),
            action: Action(Percent(0)),
            critical_power_action: CriticalPowerAction::HybridSleep,
        }));
    assert!(definition(vec![], vec![laptop]).resolve().is_ok());
}

#[test]
fn headroom_projects_the_authored_watermarks_only_on_the_configured_node() {
    let mut source = definition(vec![text("live-install")], vec![installation()]);
    let absent = source.project("live-install").expect("absent policy");
    assert!(absent.node.headroom.is_none());
    let absent = serde_json::to_value(absent).expect("projected JSON without headroom");
    assert!(absent["node"].get("headroom").is_none());

    source.horizon_configuration.generic_nodes.0[0]
        .capabilities
        .0
        .push(NodeCapability::Headroom(Headroom {
            low_watermark: LowWatermark(Gibibytes(8)),
            high_watermark: HighWatermark(Gibibytes(21)),
        }));
    let decoded = HorizonDefinition::decode(&encode(&source)).expect("authored Datom");
    assert_eq!(decoded, source);
    let result = decoded.project("live-install").expect("configured policy");
    let configured = serde_json::to_value(result).expect("projected JSON with headroom");
    assert_eq!(
        configured["node"]["headroom"],
        serde_json::json!({"low": 8, "high": 21})
    );
    assert!(
        configured["node"]["capabilities"]
            .as_array()
            .expect("capabilities")
            .contains(&serde_json::json!({"kind": "headroom", "low": 8, "high": 21}))
    );
    let unaffected = decoded.project("zeus").expect("other node's projection");
    assert!(unaffected.node.headroom.is_none());
}

#[test]
fn headroom_refuses_zero_negative_unordered_and_duplicate_policies() {
    let node = minimal_live();
    let name = node.node_name.0.clone();
    for watermarks in [
        vec![(0, 21)],
        vec![(-1, 21)],
        vec![(21, 21)],
        vec![(21, 8)],
        vec![(8, 21), (9, 31)],
    ] {
        let mut node = node.clone();
        node.capabilities.0.extend(watermarks.into_iter().map(
            |(low_watermark, high_watermark)| {
                NodeCapability::Headroom(Headroom {
                    low_watermark: LowWatermark(Gibibytes(low_watermark)),
                    high_watermark: HighWatermark(Gibibytes(high_watermark)),
                })
            },
        ));
        let source = definition(vec![], vec![node]);
        assert!(matches!(
            source.horizon_configuration.compose(source.cluster_definition),
            Err(Error::InvalidHeadroom { node }) if node == name
        ));
    }
    let mut node = node;
    node.capabilities.0.push(NodeCapability::Headroom(Headroom {
        low_watermark: LowWatermark(Gibibytes(1)),
        high_watermark: HighWatermark(Gibibytes(i64::MAX)),
    }));
    assert!(definition(vec![], vec![node]).project(&name).is_ok());
}

#[test]
fn user_synchronization_round_trips_and_projects() {
    let mut source = definition(vec![text("live-install")], vec![installation()]);
    let user = &mut source.cluster_definition.users.0[0];
    let mut key = user.user_pub_key_vector[0].clone();
    key.node_name = text("live-install");
    user.user_pub_key_vector.push(key);
    user.synchronization_vector.push(Synchronization {
        master: text("live-install"),
        replica: text("zeus"),
        tree: text("code"),
    });
    let encoded = encode(&source);
    let decoded = HorizonDefinition::decode(encoded.as_ref()).expect("new positional user record");
    let projected = decoded.project("live-install").expect("synchronization");
    assert_eq!(projected.users[0].synchronizations[0].tree, "code");
    assert_eq!(projected.users[0].synchronizations[0].replica, "zeus");
}

#[test]
fn synchronization_replica_authorizes_master_without_a_home_identity() {
    let mut source = definition(vec![text("live-install")], vec![installation()]);
    let user = &mut source.cluster_definition.users.0[0];
    user.user_pub_key_vector[0].node_name = text("live-install");
    user.synchronization_vector.push(Synchronization {
        master: text("live-install"),
        replica: text("zeus"),
        tree: text("Code"),
    });
    let master = source.project("live-install").expect("master projection");
    let replica = source.project("zeus").expect("replica account projection");
    assert!(master.users[0].has_public_key);
    assert!(!replica.users[0].has_public_key);
    assert!(
        replica.users[0]
            .ssh_public_keys
            .contains(master.users[0].ssh_public_key.as_ref().expect("master key"))
    );
    assert_eq!(replica.users[0].synchronizations[0].tree, "Code");
}

#[test]
fn synchronization_refuses_endpoint_and_tree_errors() {
    let mut source = definition(vec![text("live-install")], vec![installation()]);
    let user = &mut source.cluster_definition.users.0[0];
    let mut key = user.user_pub_key_vector[0].clone();
    key.node_name = text("live-install");
    user.user_pub_key_vector.push(key);
    user.synchronization_vector.push(Synchronization {
        master: text("live-install"),
        replica: text("zeus"),
        tree: text("code"),
    });
    assert!(source.resolve().is_ok());
    for tree in [
        "",
        "/code",
        ".",
        "..",
        "code/../private",
        "code\nroot = /",
        "code\0bad",
        "code\rbad",
        " code",
        "code ",
        "\tcode",
        "code\t",
    ] {
        let mut invalid = source.clone();
        invalid.cluster_definition.users.0[0].synchronization_vector[0].tree = text(tree);
        assert!(
            matches!(
                invalid.resolve(),
                Err(Error::SynchronizationInvalidTree { .. })
            ),
            "{tree:?}"
        );
    }
    let mut invalid = source.clone();
    invalid.cluster_definition.users.0[0].synchronization_vector[0].replica = text("absent");
    assert!(matches!(
        invalid.resolve(),
        Err(Error::SynchronizationUnknownNode { .. })
    ));
    let mut invalid = source.clone();
    invalid.cluster_definition.users.0[0].synchronization_vector[0].replica = text("live-install");
    assert!(matches!(
        invalid.resolve(),
        Err(Error::SynchronizationSameNode { .. })
    ));
    let mut invalid = source.clone();
    invalid.cluster_definition.users.0[0]
        .user_pub_key_vector
        .clear();
    assert!(matches!(
        invalid.resolve(),
        Err(Error::SynchronizationUserAbsent { .. })
    ));
    for tree in ["code", "code/nested"] {
        let mut invalid = source.clone();
        let mut duplicate = invalid.cluster_definition.users.0[0].synchronization_vector[0].clone();
        duplicate.tree = text(tree);
        invalid.cluster_definition.users.0[0]
            .synchronization_vector
            .push(duplicate);
        assert!(matches!(
            invalid.resolve(),
            Err(Error::SynchronizationOverlappingTrees { .. })
        ));
    }
}

#[test]
fn memory_ceiling_and_battery_care_project_only_on_the_configured_node() {
    let mut source = definition(Vec::new(), vec![installation(), local_vm()]);
    let absent = source.project("zeus").expect("absent ceiling and care");
    assert!(absent.node.memory_ceiling.is_none());
    assert!(absent.node.battery_care.is_none());
    let absent = serde_json::to_value(absent).expect("projected JSON without them");
    assert!(absent["node"].get("memoryCeiling").is_none());
    assert!(absent["node"].get("batteryCare").is_none());
    assert_eq!(absent["node"]["behavesAs"]["memoryCeiling"], false);
    assert_eq!(absent["node"]["behavesAs"]["batteryCare"], false);

    source.cluster_definition.cluster_nodes.0[0]
        .capabilities
        .0
        .extend([
            NodeCapability::MemoryCeiling(MemoryCeiling {
                user_share: UserShare(Percent(60)),
                system_share: SystemShare(Percent(20)),
            }),
            NodeCapability::BatteryCare(BatteryCare {
                resume: Resume(Percent(75)),
                limit: Limit(Percent(80)),
                full_every: FullEvery(Days(30)),
            }),
        ]);
    let encoded = encode(&source);
    assert!(encoded.contains("MemoryCeiling.{ 60 20 }"), "{encoded}");
    assert!(encoded.contains("BatteryCare.{ 75 80 30 }"), "{encoded}");
    let decoded = HorizonDefinition::decode(encoded.as_ref()).expect("authored Datom");
    assert_eq!(decoded, source);
    let configured = serde_json::to_value(decoded.project("zeus").expect("configured"))
        .expect("projected JSON with them");
    assert_eq!(
        configured["node"]["memoryCeiling"],
        serde_json::json!({"userShare": 60, "systemShare": 20})
    );
    assert_eq!(
        configured["node"]["batteryCare"],
        serde_json::json!({"resume": 75, "limit": 80, "fullEvery": 30})
    );
    let capabilities = configured["node"]["capabilities"]
        .as_array()
        .expect("capabilities");
    assert!(capabilities.contains(
        &serde_json::json!({"kind": "memoryCeiling", "userShare": 60, "systemShare": 20})
    ));
    assert!(capabilities.contains(
        &serde_json::json!({"kind": "batteryCare", "resume": 75, "limit": 80, "fullEvery": 30})
    ));
    assert_eq!(configured["node"]["behavesAs"]["memoryCeiling"], true);
    assert_eq!(configured["node"]["behavesAs"]["batteryCare"], true);
    let unaffected = decoded.project("mercury").expect("other node's projection");
    assert!(unaffected.node.memory_ceiling.is_none());
    assert!(unaffected.node.battery_care.is_none());
}

#[test]
fn memory_ceiling_refuses_out_of_range_shares_no_reserve_and_duplicates() {
    let node = minimal_live();
    let name = node.node_name.0.clone();
    for shares in [
        vec![(0, 20)],
        vec![(60, 0)],
        vec![(100, 1)],
        vec![(60, 40)],
        vec![(62, 15), (60, 20)],
    ] {
        let mut node = node.clone();
        node.capabilities
            .0
            .extend(shares.into_iter().map(|(user_share, system_share)| {
                NodeCapability::MemoryCeiling(MemoryCeiling {
                    user_share: UserShare(Percent(user_share)),
                    system_share: SystemShare(Percent(system_share)),
                })
            }));
        let source = definition(vec![], vec![node]);
        assert!(matches!(
            source.horizon_configuration.compose(source.cluster_definition),
            Err(Error::InvalidMemoryCeiling { node }) if node == name
        ));
    }
    let mut node = node;
    node.capabilities
        .0
        .push(NodeCapability::MemoryCeiling(MemoryCeiling {
            user_share: UserShare(Percent(62)),
            system_share: SystemShare(Percent(15)),
        }));
    assert!(definition(vec![], vec![node]).project(&name).is_ok());
}

#[test]
fn battery_care_refuses_unordered_levels_a_level_above_full_and_duplicates() {
    let node = minimal_live();
    let name = node.node_name.0.clone();
    for cares in [
        vec![(0, 80, 30)],
        vec![(80, 80, 30)],
        vec![(85, 80, 30)],
        vec![(75, 101, 30)],
        vec![(75, 80, 0)],
        vec![(75, 80, 30), (40, 60, 14)],
    ] {
        let mut node = node.clone();
        node.capabilities
            .0
            .extend(cares.into_iter().map(|(resume, limit, full_every)| {
                NodeCapability::BatteryCare(BatteryCare {
                    resume: Resume(Percent(resume)),
                    limit: Limit(Percent(limit)),
                    full_every: FullEvery(Days(full_every)),
                })
            }));
        let source = definition(vec![], vec![node]);
        assert!(matches!(
            source.horizon_configuration.compose(source.cluster_definition),
            Err(Error::InvalidBatteryCare { node }) if node == name
        ));
    }
    let mut node = node;
    node.capabilities
        .0
        .push(NodeCapability::BatteryCare(BatteryCare {
            resume: Resume(Percent(99)),
            limit: Limit(Percent(100)),
            full_every: FullEvery(Days(1)),
        }));
    assert!(definition(vec![], vec![node]).project(&name).is_ok());
}

#[test]
fn media_center_projects_its_session_and_home_paths() {
    let mut source = definition(Vec::new(), vec![installation(), local_vm()]);
    let absent = serde_json::to_value(source.project("zeus").expect("no media center"))
        .expect("projected JSON");
    assert_eq!(absent["node"]["behavesAs"]["mediaCenter"], false);
    assert!(absent["node"].get("mediaCenter").is_none());
    assert!(absent["users"][0].get("home").is_none());

    source.horizon_configuration.home_root_option = Some(HomeRoot(text("/people")));
    source
        .horizon_configuration
        .media_center_configuration_option = Some(MediaCenterConfiguration {
        user_name: UserName(text("player")),
        resident_terminal: ResidentTerminal(3),
        auxiliary_terminal: AuxiliaryTerminal(9),
        media_directory: MediaDirectory(HomePath(text("Library/Media"))),
    });
    for (policy, startup, terminal) in [
        (MediaCenter::Resident, "Resident", 3),
        (MediaCenter::Auxiliary, "Auxiliary", 9),
    ] {
        let mut source = source.clone();
        source.cluster_definition.cluster_nodes.0[0]
            .capabilities
            .0
            .push(NodeCapability::MediaCenter(policy));
        let encoded = encode(&source);
        assert!(
            encoded.contains(&format!("MediaCenter.{startup}")),
            "{encoded}"
        );
        let decoded = HorizonDefinition::decode(encoded.as_ref()).expect("authored Datom");
        assert_eq!(decoded, source);
        let projected = serde_json::to_value(decoded.project("zeus").expect("zeus projects"))
            .expect("projected JSON");
        assert_eq!(projected["node"]["behavesAs"]["mediaCenter"], true);
        assert_eq!(
            projected["node"]["mediaCenter"],
            serde_json::json!({
                "startup": startup, "userName": "player", "terminal": terminal,
                "home": "/people/player", "mediaDirectory": "/people/player/Library/Media"
            })
        );
        assert_eq!(projected["users"][0]["home"], "/people/li");
    }
}

#[test]
fn media_center_requires_both_settings_and_a_directory_in_its_own_home() {
    let mut node = minimal_live();
    let name = node.node_name.0.clone();
    node.capabilities
        .0
        .push(NodeCapability::MediaCenter(MediaCenter::Resident));
    let mut source = definition(vec![], vec![node]);
    assert!(
        matches!(source.resolve(), Err(Error::UnconfiguredMediaCenter { node }) if node == name)
    );
    source
        .horizon_configuration
        .media_center_configuration_option = Some(MediaCenterConfiguration {
        user_name: UserName(text("player")),
        resident_terminal: ResidentTerminal(1),
        auxiliary_terminal: AuxiliaryTerminal(8),
        media_directory: MediaDirectory(HomePath(text("Media"))),
    });
    assert!(
        matches!(source.resolve(), Err(Error::UnconfiguredMediaCenter { node }) if node == name)
    );
    source.horizon_configuration.home_root_option = Some(HomeRoot(text("/people")));
    assert!(source.resolve().is_ok());
    for path in ["", "/Media", "../Media", "a/../Media", "."] {
        source
            .horizon_configuration
            .media_center_configuration_option
            .as_mut()
            .unwrap()
            .media_directory = MediaDirectory(HomePath(text(path)));
        assert!(
            matches!(source.resolve(), Err(Error::InvalidMediaDirectory(directory)) if directory == path)
        );
    }
}

#[test]
fn media_center_refuses_opposite_and_identical_duplicate_startup_policies() {
    let node = minimal_live();
    let name = node.node_name.0.clone();
    for (first, second) in [
        (MediaCenter::Resident, MediaCenter::Auxiliary),
        (MediaCenter::Auxiliary, MediaCenter::Auxiliary),
    ] {
        let mut node = node.clone();
        node.capabilities.0.extend([
            NodeCapability::MediaCenter(first),
            NodeCapability::MediaCenter(second),
        ]);
        let source = definition(vec![], vec![node]);
        assert!(matches!(
            source.horizon_configuration.compose(source.cluster_definition),
            Err(Error::DuplicateMediaCenter { node }) if node == name
        ));
    }
}

#[test]
fn every_node_capability_reaches_nix_as_a_boolean_under_its_own_name() {
    let source = definition(Vec::new(), vec![installation(), local_vm()]);
    let projected = serde_json::to_value(source.project("zeus").expect("zeus projects"))
        .expect("projected JSON");
    let behaves_as = &projected["node"]["behavesAs"];
    for held in ["router", "nixBuilder", "vmHost", "vmTesting", "webHost"] {
        assert_eq!(behaves_as[held], true, "{held}");
    }
    for absent in [
        "center",
        "graphical",
        "nixCache",
        "gitServer",
        "tailnetClient",
        "headroom",
        "memoryCeiling",
        "batteryCare",
        "mediaCenter",
    ] {
        assert_eq!(behaves_as[absent], false, "{absent}");
    }
    let capability_count = projected["node"]["capabilities"]
        .as_array()
        .expect("capabilities")
        .len();
    assert_eq!(capability_count, 5);
}

#[test]
fn sizes_reach_nix_as_the_magnitudes_they_reach() {
    let source = definition(vec![text("live-install-minimal")], vec![installation()]);
    let zeus = serde_json::to_value(source.project("zeus").expect("zeus projects"))
        .expect("projected JSON");
    assert_eq!(zeus["node"]["size"], "Max");
    assert_eq!(
        zeus["node"]["sizeAtLeast"],
        serde_json::json!({"min": true, "medium": true, "large": true, "max": true})
    );
    let minimal = serde_json::to_value(
        source
            .project("live-install-minimal")
            .expect("minimal live projects"),
    )
    .expect("projected JSON");
    assert_eq!(minimal["node"]["size"], "Min");
    assert_eq!(
        minimal["node"]["sizeAtLeast"],
        serde_json::json!({"min": true, "medium": false, "large": false, "max": false})
    );
    for user in minimal["users"].as_array().expect("users") {
        assert_eq!(user["size"], "Min", "the node's size caps every user's");
        assert_eq!(
            user["sizeAtLeast"],
            serde_json::json!({"min": true, "medium": false, "large": false, "max": false})
        );
    }
}

#[test]
fn user_capabilities_reach_nix_as_booleans_for_the_viewpoint_node() {
    let mut definition = definition(Vec::new(), vec![installation(), local_vm()]);
    definition.cluster_definition.users.0[0].user_pub_key_vector = vec![
        UserPubKey {
            node_name: text("zeus"),
            ssh_pub_key: text("AAAAuser"),
            keygrip: text("keygrip"),
            user_capability_vector: vec![
                UserCapability::AgentStack,
                UserCapability::NexusDevelopment,
                UserCapability::UsageBeat,
            ],
        },
        UserPubKey {
            node_name: text("mercury"),
            ssh_pub_key: text("AAAAother"),
            keygrip: text("other-keygrip"),
            user_capability_vector: vec![
                UserCapability::AgentStack,
                UserCapability::CodexCandidate,
            ],
        },
    ];
    let encoded = encode(&definition);
    assert!(
        encoded.contains("[ AgentStack NexusDevelopment UsageBeat ]"),
        "{encoded}"
    );
    let decoded = HorizonDefinition::decode(encoded.as_ref()).expect("capabilities decode");
    assert_eq!(decoded, definition);
    assert!(
        HorizonDefinition::decode(encoded.replace("UsageBeat", "FlowHeartbeat").as_ref()).is_err(),
        "the previous text name is not an alias"
    );

    let zeus = serde_json::to_value(&decoded.project("zeus").expect("zeus").users[0])
        .expect("user serializes");
    assert_eq!(
        zeus["hasEnabled"],
        serde_json::json!({
            "agentStack": true,
            "codexCandidate": false,
            "stableCodex": false,
            "nexusDevelopment": true,
            "usageBeat": true
        })
    );
    assert_eq!(
        zeus["capabilities"],
        serde_json::json!(["AgentStack", "NexusDevelopment", "UsageBeat"])
    );
    let mercury = decoded.project("mercury").expect("mercury");
    assert!(mercury.users[0].has_enabled.agent_stack);
    assert!(!mercury.users[0].has_enabled.usage_beat);

    let mut unlisted = decoded.clone();
    unlisted.cluster_definition.users.0[0]
        .user_pub_key_vector
        .remove(0);
    let zeus = serde_json::to_value(&unlisted.project("zeus").expect("zeus").users[0])
        .expect("user serializes");
    assert_eq!(
        zeus["hasEnabled"],
        serde_json::json!({
            "agentStack": false,
            "codexCandidate": false,
            "stableCodex": false,
            "nexusDevelopment": false,
            "usageBeat": false
        })
    );
}

#[test]
fn usage_beat_requires_agent_stack_on_the_selected_node() {
    let mut definition = definition(Vec::new(), vec![installation(), local_vm()]);
    let user = &mut definition.cluster_definition.users.0[0];
    user.user_pub_key_vector[0].user_capability_vector = vec![UserCapability::AgentStack];
    let mut other_key = user.user_pub_key_vector[0].clone();
    other_key.node_name = text("mercury");
    other_key.user_capability_vector = vec![UserCapability::UsageBeat];
    user.user_pub_key_vector.push(other_key);
    let expected = |result| {
        matches!(result, Error::UsageBeatWithoutAgentStack { user, node }
            if user == "li" && node == "mercury")
    };
    assert!(expected(
        definition
            .project("zeus")
            .expect_err("reject at projection")
    ));
    assert!(expected(
        definition
            .horizon_configuration
            .compose(definition.cluster_definition)
            .expect_err("reject at composition")
    ));
}

#[test]
fn usage_beat_selects_at_most_one_node_per_user() {
    let mut definition = definition(Vec::new(), vec![installation(), local_vm()]);
    let user = &mut definition.cluster_definition.users.0[0];
    user.user_pub_key_vector[0].user_capability_vector =
        vec![UserCapability::AgentStack, UserCapability::UsageBeat];
    let mut other_key = user.user_pub_key_vector[0].clone();
    other_key.node_name = text("mercury");
    user.user_pub_key_vector.push(other_key);
    let composed = definition
        .horizon_configuration
        .clone()
        .compose(definition.cluster_definition.clone());
    assert!(matches!(
        composed,
        Err(Error::UsageBeatMultipleNodes { user, first, second })
            if user == "li" && first == "zeus" && second == "mercury"
    ));
    assert!(matches!(
        definition.project("mercury"),
        Err(Error::UsageBeatMultipleNodes { .. })
    ));

    let user = &mut definition.cluster_definition.users.0[0];
    let mut other_user = user.clone();
    other_user.user_name = text("another");
    other_user.user_pub_key_vector.remove(0);
    user.user_pub_key_vector.pop();
    definition.cluster_definition.users.0.push(other_user);
    let mercury = definition
        .project("mercury")
        .expect("different users may choose different nodes");
    assert!(!mercury.users[0].has_enabled.usage_beat);
    assert!(mercury.users[1].has_enabled.usage_beat);
}

#[test]
fn compose_command_reads_and_prints_with_its_head() {
    let request =
        "Compose.{ /etc/horizon/configuration.datom /etc/horizon/cluster-definition.datom }";
    let command = CompositionCommand::decode(request).expect("the Compose command reads");
    assert_eq!(
        command,
        CompositionCommand::Compose(CompositionRequest {
            first_string: text("/etc/horizon/configuration.datom"),
            second_string: text("/etc/horizon/cluster-definition.datom"),
        })
    );
    assert_eq!(command.datomize(vec![]).protosize().compact(), request);
    assert!(CompositionCommand::decode("{ /a /b }").is_err());
    // A minted word of a carried open enum has no text form yet
    // (`CarriedMintHasNoForm`), bare or with a request.
    assert!(CompositionCommand::decode("weaving").is_err());
    assert!(CompositionCommand::decode("weaving.{ /a /b }").is_err());
}

#[test]
fn persona_development_reads_and_prints_as_before() {
    let mut zeus = installation();
    zeus.capabilities
        .0
        .push(NodeCapability::PersonaDevelopment(vec![
            PersonaCapability::GitoliteServer,
        ]));
    let definition = definition(Vec::new(), vec![zeus, local_vm()]);
    let encoded = encode(&definition);
    assert!(
        encoded.contains("PersonaDevelopment.[ GitoliteServer ]"),
        "{encoded}"
    );
    let decoded = HorizonDefinition::decode(encoded.as_ref()).expect("the definition reads");
    assert_eq!(decoded, definition);
    assert_eq!(encode(&decoded), encoded);
    let horizon = decoded.project("zeus").expect("zeus projects");
    assert_eq!(
        horizon
            .node
            .capabilities
            .iter()
            .find(|capability| matches!(capability, Capability::PersonaDevelopment { .. })),
        Some(&Capability::PersonaDevelopment {
            capabilities: vec!["GitoliteServer".to_owned()],
        })
    );
}

#[test]
fn domain_provider_and_site_renderer_read_and_print_as_before() {
    let definition = definition(Vec::new(), vec![installation(), local_vm()]);
    let encoded = encode(&definition);
    assert!(
        encoded.contains("{ goldragon.criome.net Cloudflare }"),
        "{encoded}"
    );
    assert!(
        encoded.contains("WebHost.[ { example.com github:org/site/rev MarkdownStatic } ]"),
        "{encoded}"
    );
    let decoded = HorizonDefinition::decode(encoded.as_ref()).expect("the definition reads");
    assert_eq!(decoded, definition);
    assert_eq!(encode(&decoded), encoded);
    let horizon = decoded.project("zeus").expect("zeus projects");
    assert_eq!(horizon.domains[0].provider, "Cloudflare");
    assert!(horizon.node.capabilities.iter().any(|capability| matches!(
        capability,
        Capability::WebHost { sites } if sites[0].renderer == "MarkdownStatic"
    )));
}

#[test]
fn an_open_word_is_a_minted_uncapitalized_word_and_projects_by_name() {
    let definition = definition(Vec::new(), vec![installation(), local_vm()]);
    let encoded = encode(&definition);
    let minted = encoded.replace(
        "{ goldragon.criome.net Cloudflare }",
        "{ goldragon.criome.net weaving }",
    );
    assert_ne!(minted, encoded);
    let decoded = HorizonDefinition::decode(minted.as_ref()).expect("a minted word reads");
    assert_eq!(encode(&decoded), minted);
    assert_eq!(
        decoded.project("zeus").expect("zeus projects").domains[0].provider,
        "weaving"
    );
    let capitalized = encoded.replace(
        "{ goldragon.criome.net Cloudflare }",
        "{ goldragon.criome.net Weaving }",
    );
    assert!(HorizonDefinition::decode(capitalized.as_ref()).is_err());
}

#[test]
fn fixed_and_added_horizon_words_round_trip_and_project_by_their_authored_names() {
    let mut installation = installation();
    installation
        .capabilities
        .0
        .push(NodeCapability::PersonaDevelopment(vec![
            PersonaCapability::GitoliteServer,
        ]));
    let definition = definition(Vec::new(), vec![installation]);
    let fixed = encode(&definition);
    assert!(
        fixed.contains("WebHost.[ { example.com github:org/site/rev MarkdownStatic } ]"),
        "{fixed}"
    );
    assert!(
        fixed.contains("PersonaDevelopment.[ GitoliteServer ]"),
        "{fixed}"
    );
    assert!(
        fixed.contains("[ { goldragon.criome.net Cloudflare } ]"),
        "{fixed}"
    );
    let fixed_read = HorizonDefinition::decode(fixed.as_ref()).expect("the fixed words read");
    assert_eq!(encode(&fixed_read), fixed);

    let added = fixed
        .replace("MarkdownStatic", "siteGenerator")
        .replace("GitoliteServer", "repositoryHost")
        .replace("Cloudflare", "domainProvider");
    let added_read = HorizonDefinition::decode(added.as_ref()).expect("the added words read");
    assert_eq!(encode(&added_read), added);
    let horizon = added_read.project("zeus").expect("the added words project");
    assert_eq!(horizon.domains[0].provider, "domainProvider");
    assert!(horizon.node.capabilities.iter().any(|capability| {
        matches!(
            capability,
            Capability::WebHost { sites }
                if sites[0].renderer == "siteGenerator"
        )
    }));
    assert!(horizon.node.capabilities.iter().any(|capability| {
        matches!(
            capability,
            Capability::PersonaDevelopment { capabilities }
                if capabilities == &["repositoryHost"]
        )
    }));
}

const OLD_HARDWARE_CONFIG: &str = "{ [] { criome [] } None None }";
const HARDWARE_CLUSTER: &str = "{
    fixture [
      { atlas Live.{} Min Min
        Metal.{ X86_64 { 2 Some.fixture-model None None None Some.[ fixture-added ] } }
        { Qwerty None } { [] None None [] None } { ssh-public None None } Some.True
        [ HardwareVideo.{} ] None }
      { other Live.{} Min Min
        Metal.{ X86_64 { 2 None None None None } }
        { Qwerty None } { [] None None [] None } { ssh-public None None } Some.True [] None }
    ] [] [] [] { Max [] [] [] } None }";

#[test]
fn authored_hardware_projects_only_node_parts_and_remains_in_the_authored_round_trip() {
    let config = AuthoredHorizonConfiguration::decode(
        "{ [] { criome [] } None None Some.{
          [ { PartName.fixture-graphics [ DecodesH264 DecodesHevc ] [] }
            { PartName.fixture-added [ DecodesVp9 DecodesMpeg2 ] [] }
            { PartName.unrelated [ DecodesVc1 ] [] }
            { DeviceName.fixture-device [ DecodesAv1 ] [] }
            { Pair.{ fixture-graphics fixture-device } [ DecodesVp8 ] [ LargestLc3.48_4 ] } ]
          [ { fixture-model [ fixture-graphics ] } ] } }",
    )
    .expect("hardware catalogue");
    let cluster = AuthoredClusterDefinition::decode(HARDWARE_CLUSTER).expect("hardware cluster");
    let definition = AuthoredHorizonComposing::compose(config, cluster).expect("compose");
    let authored = definition.datomize(vec![]).protosize().compact();
    let received = AuthoredHorizonDefinition::decode(&authored).expect("read composed proposal");
    assert_eq!(received, definition);
    assert!(HorizonDefinition::decode(&authored).is_err());
    let wire = rkyv::to_bytes::<rkyv::rancor::Error>(&received).expect("archive authored proposal");
    let received = rkyv::from_bytes::<AuthoredHorizonDefinition, rkyv::rancor::Error>(&wire)
        .expect("restore authored proposal");
    assert_eq!(received, definition);
    let projected = serde_json::to_value(received.project("atlas").expect("target")).unwrap();
    let flags = serde_json::json!({
        "av1": false, "h264": true, "hevc": true, "mjpeg": false, "mpeg2video": true,
        "vc1": false, "vp8": false, "vp9": true
    });
    assert_eq!(projected["node"]["videoDecoders"], flags);
    assert!(
        projected["exNodes"]["other"]["videoDecoders"]
            .as_object()
            .unwrap()
            .values()
            .all(|v| v.as_bool() == Some(false))
    );
    assert!(
        projected["node"]["capabilities"]
            .as_array()
            .unwrap()
            .iter()
            .any(|capability| capability["kind"] == "hardwareVideo")
    );
}

#[test]
fn only_an_omitted_hardware_tail_keeps_the_exact_predecessor_shape() {
    let legacy_cluster = HARDWARE_CLUSTER.replace(" Some.[ fixture-added ]", "");
    let legacy = format!("{{ {OLD_HARDWARE_CONFIG} {legacy_cluster} }}");
    let legacy = HorizonDefinition::decode(&legacy).unwrap();
    let canonical = legacy.datomize(vec![]).protosize().compact();

    let authored = AuthoredHorizonDefinition::decode(&canonical).unwrap();
    assert!(!authored.has_hardware_data());
    assert_eq!(authored.datomize(vec![]).protosize().compact(), canonical);
    assert_eq!(HorizonDefinition::from(authored.clone()), legacy);
    assert!(
        authored
            .project("atlas")
            .unwrap()
            .node
            .video_decoders
            .is_none()
    );

    for bad in [
        format!("{{ {{ [] {{ criome [] }} None None None }} {legacy_cluster} }}"),
        format!(
            "{{ {OLD_HARDWARE_CONFIG} {} }}",
            HARDWARE_CLUSTER.replace("Some.[ fixture-added ]", "None"),
        ),
        canonical.replace(
            "Some.fixture-model None None None",
            "Some.fixture-model None None None None None",
        ),
        canonical.replace(
            "Some.fixture-model None None None",
            "Some.fixture-model None None None []",
        ),
        canonical.replace(
            "Some.fixture-model None None None",
            "Some.ThinkPadT14Gen5Intel None Some.12 Some.32 None",
        ),
    ] {
        assert_ne!(bad, canonical);
        assert!(AuthoredHorizonDefinition::decode(&bad).is_err(), "{bad}");
    }
}

#[test]
fn work_limits_belong_to_the_selected_account_without_enabling_video() {
    let base = definition(vec![text("live-install")], vec![installation()]);
    let old = encode(&base);
    let plain = AuthoredHorizonDefinition::decode(&old).unwrap();
    assert!(!plain.has_projection_data());
    assert_eq!(plain.datomize(vec![]).protosize().compact(), old);
    let unbounded = serde_json::to_value(plain.project("zeus").unwrap()).unwrap();
    assert!(unbounded["node"].get("workMemoryBudget").is_none());
    let config = base
        .horizon_configuration
        .datomize(vec![])
        .protosize()
        .compact();
    let cluster = base
        .cluster_definition
        .datomize(vec![])
        .protosize()
        .compact();
    let prefix = cluster.strip_suffix('}').unwrap();
    let row = "{ zeus 28 16 Some.28 Some.3 Some.0 [ { li None } ] None }";
    let with = |rows: &str| format!("{prefix} Some.[ {rows} ] }}");
    let compose = |membership: &str| {
        AuthoredHorizonConfiguration::decode(&config)
            .unwrap()
            .compose(AuthoredClusterDefinition::decode(membership).unwrap())
    };
    let authored = compose(&with(row)).unwrap();
    let wire = authored.datomize(vec![]).protosize().compact();
    let restored = AuthoredHorizonDefinition::decode(&wire).unwrap();
    assert_eq!(restored, authored);
    assert!(restored.has_projection_data());
    assert!(!restored.has_hardware_data());
    let expected = serde_json::json!({
        "sharedPercent":28, "jobPercent":16, "markedJobMaxPercent":28,
        "recoveryPercent":3, "swapMax":0, "sshAccounts":{"li":null}
    });
    let mut node = serde_json::to_value(restored.project("zeus").unwrap()).unwrap();
    assert_eq!(
        node["node"]
            .as_object_mut()
            .unwrap()
            .remove("workMemoryBudget"),
        Some(expected.clone())
    );
    assert_eq!(node, unbounded);
    let remote = restored.project("live-install").unwrap();
    assert!(remote.node.work_memory_budget.is_none());
    assert_eq!(
        serde_json::to_value(&remote.ex_nodes["zeus"].work_memory_budget).unwrap(),
        expected
    );

    let sparse = compose(&with(
        "{ zeus 28 16 None None None [ { li Some./bin/sh } ] Some.[] }",
    ))
    .unwrap();
    let view = serde_json::to_value(sparse.project("zeus").unwrap()).unwrap();
    assert_eq!(
        view["node"]["workMemoryBudget"],
        serde_json::json!({
            "sharedPercent":28, "jobPercent":16, "sshAccounts":{"li":"/bin/sh"}, "outsideCommands":[]
        })
    );
    assert!(AuthoredClusterDefinition::decode(&format!("{prefix} None }}")).is_err());
    for invalid in [
        format!("{row} {row}"),
        row.replace("zeus", "missing"),
        row.replace("28 16", "16 16"),
        row.replace("Some.28", "Some.29"),
        row.replace("Some.3", "Some.0"),
        row.replace("Some.0", "Some.-1"),
        row.replace("li None", "absent None"),
        row.replace("{ li None }", "{ li None } { li None }"),
    ] {
        assert!(compose(&with(&invalid)).is_err(), "{invalid}");
    }
}
