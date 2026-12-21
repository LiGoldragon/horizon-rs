//! Exhaustive field and variant mappings from the two frozen schemas.

use super::{writer_019, writer_020};
use crate::generated::horizon as canonical;

pub(super) trait Canonicalizing {
    type Canonical;

    fn canonicalize(self) -> Self::Canonical;
}

macro_rules! unchanged {
    ($($kind:ty),+ $(,)?) => {$(
        impl Canonicalizing for $kind {
            type Canonical = Self;

            fn canonicalize(self) -> Self::Canonical {
                self
            }
        }
    )+};
}

unchanged!(String, bool, i64, datom_codec::Decimal);

impl<Value: Canonicalizing> Canonicalizing for Option<Value> {
    type Canonical = Option<Value::Canonical>;

    fn canonicalize(self) -> Self::Canonical {
        self.map(Canonicalizing::canonicalize)
    }
}

impl<Value: Canonicalizing> Canonicalizing for Vec<Value> {
    type Canonical = Vec<Value::Canonical>;

    fn canonicalize(self) -> Self::Canonical {
        self.into_iter().map(Canonicalizing::canonicalize).collect()
    }
}

macro_rules! records {
    ($writer:ident; $($record:ident { $($field:ident),* $(,)? } $([$new:ident = $value:expr])*),+ $(,)?) => {$(
        impl Canonicalizing for $writer::$record {
            type Canonical = canonical::$record;

            fn canonicalize(self) -> Self::Canonical {
                let $writer::$record { $($field),* } = self;
                canonical::$record {
                    $($field: $field.canonicalize(),)*
                    $($new: $value,)*
                }
            }
        }
    )+};
}

macro_rules! variants {
    ($writer:ident; $($kind:ident { $($case:ident $(($payload:ident))?),+ $(,)? }),+ $(,)?) => {$(
        impl Canonicalizing for $writer::$kind {
            type Canonical = canonical::$kind;

            fn canonicalize(self) -> Self::Canonical {
                match self {
                    $($writer::$kind::$case $(($payload))? =>
                        canonical::$kind::$case $(($payload.canonicalize()))?,)+
                }
            }
        }
    )+};
}

macro_rules! common_definition {
    ($writer:ident $(, $battery:ident($policy:ident))?) => {
        records!($writer;
            HorizonDefinition { horizon_configuration, cluster_definition },
            HorizonConfiguration { generic_nodes, domain_configuration },
            ClusterDefinition { cluster_name, cluster_nodes, generic_node_names, users, domains, cluster_trust } [home_root_option = None],
            DomainConfiguration { string, domain_name_vector },
            DomainDefinition { domain_name, domain_provider },
            ClusterTrust { magnitude, cluster_trust_entry_vector, node_trust_entry_vector, user_trust_entry_vector },
            ClusterTrustEntry { cluster_name, magnitude },
            NodeTrustEntry { node_name, magnitude },
            UserTrustEntry { user_name, magnitude },
            UserPubKey { node_name, ssh_pub_key, keygrip, user_capability_vector },
            NodeDefinition {
                node_name, node_variant, first_magnitude, second_magnitude, machine_definition,
                node_environment, node_network, node_keys, boolean_option, capabilities,
                fixed_location_option,
            },
            LiveDefinition {},
            Installation { bootloader, disk_layout_vector, swap_device_vector },
            DiskLayout { device_path, mount_path, fs_type, string_vector },
            SwapDevice { device_path, integer_option },
            Metal_Data { architecture, hardware },
            VirtualMachine_Data { virtual_machine_host, hardware, integer_option },
            Cluster_Data { node_name, node_name_vector, user_name_option, architecture_option },
            External_Data { string, architecture },
            Hardware {
                integer, model_name_option, mother_board_option, first_integer_option,
                second_integer_option, location_option,
            },
            NodeEnvironment { keyboard, compressed_swap_option },
            CompressedSwap { integer },
            NodeNetwork { link_local_ip_vector, node_ip_option, wireguard_pub_key_option, wireguard_proxy_vector, router_interfaces_option },
            WireguardProxy { wireguard_pub_key, string, node_ip },
            RouterInterfaces {
                first_interface, second_interface, wlan_band, integer, wlan_standard,
                secret_reference_option, backup_wireless_option, country_code,
            },
            BackupWireless {
                interface, wireless_network_name, wlan_band, integer, wlan_standard,
                secret_reference,
            },
            SecretReference { secret_name },
            NodeKeys { ssh_pub_key, nix_pub_key_option, yggdrasil_key_option },
            YggdrasilKey { ygg_pub_key, ygg_address, ygg_subnet },
            FixedLocation { first_decimal, second_decimal, third_decimal, fourth_decimal },
            NoSettings {},
            VmTesting_Data { boolean, string, string_option },
            TailnetController_Data {
                certificate_authority_option, tls_certificate_reference, tls_key_reference,
            },
            TlsCertificateReference { secret_name },
            TlsKeyReference { secret_name },
            VmHost_Data { tap_subnet, kvm_availability, integer_option },
            HostedSite { served_domain, site_source, site_renderer },
            UsbDownlink_Data { ipv4_cidr },
            RouterUsbParentPowerIdentity {
                pci_controller_address, integer, usb_vendor_id, usb_product_id,
                usb_device_revision, usb_serial_number,
            },
        );
        variants!($writer;
            Architecture { X86_64, Arm64 },
            UserRole { Code, Multimedia, Unlimited },
            Magnitude { Zero, Min, Medium, Large, Max },
            Keyboard { Qwerty, Colemak },
            Style { Vim, Emacs },
            Editor { Codium, Emacs },
            TextSize { ExtraSmall, Small, Medium, Large, ExtraLarge },
            Bootloader { Uefi, Mbr, Uboot },
            DomainProvider { Cloudflare },
            WlanBand { TwoG, FiveG, SixG },
            WlanStandard { Wifi4, Wifi6, Wifi7 },
            KvmAvailability { Available, Absent },
            SiteRenderer { MarkdownStatic },
            FsType { Ext2, Ext3, Ext4, Btrfs, Xfs, Zfs, F2fs, Bcachefs, Vfat, Exfat, Ntfs, Tmpfs },
            PersonaCapability { GitoliteServer },
            UserCapability { AgentStack, CodexCandidate, StableCodex },
            NodeVariant { Live(value), Installation(value) },
            MachineDefinition { Metal(value), VirtualMachine(value) },
            VirtualMachineHost { Cluster(value), External(value) },
            NodeCapability {
                $($battery($policy),)?
                Graphical(value), Center(value), LargeAi(value), Router(value), Edge(value),
                NextGeneration(value), LowPower(value), TestVm(value), VmTesting(value),
                CloudNode(value), Printing(value), HardwareVideo(value), Nordvpn(value),
                WifiCertificate(value), TailnetClient(value), TailnetController(value),
                NixBuilder(value), NixCache(value), OpenCodeTesting(value),
                PersonaDevelopment(value), VmHost(value), WebHost(value), UsbDownlink(value),
                GitServer(value), RouterUsbParentPowerOn(value), PreferredWiredInternet(value),
            },
        );
    };
}

common_definition!(writer_019, BatteryPowerPolicy(value));
common_definition!(writer_020);

records!(writer_019;
    UserDefinition {
        user_name, user_role, magnitude, keyboard, style, github_id_option, boolean_option,
        user_pub_key_vector, editor_option, text_size_option, synchronization_vector,
    } [local_mounts = Vec::new()],
    Synchronization { master, replica, tree },
    BatteryPowerPolicy { low, critical, action, critical_power_action },
);
variants!(writer_019; CriticalPowerAction { HybridSleep, Hibernate, PowerOff, Suspend, Ignore });

impl Canonicalizing for writer_019::MotherBoard {
    type Canonical = canonical::MotherBoard;

    fn canonicalize(self) -> Self::Canonical {
        match self {
            Self::Ondyfaind => canonical::MotherBoard::Undefined,
        }
    }
}

records!(writer_020;
    UserDefinition {
        user_name, user_role, magnitude, keyboard, style, github_id_option, boolean_option,
        user_pub_key_vector, editor_option, text_size_option,
    } [synchronization_vector = Vec::new()] [local_mounts = Vec::new()],
);
variants!(writer_020; MotherBoard { Undefined });
