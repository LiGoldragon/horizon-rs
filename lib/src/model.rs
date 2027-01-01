//! Datom-free, portable result of an actualized Horizon viewpoint.

use serde::Serialize;
use std::collections::BTreeMap;

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Horizon {
    pub cluster: String,
    pub tailnet_base_domain: String,
    pub trusted_build_public_keys: Vec<String>,
    pub node: Node,
    pub ex_nodes: BTreeMap<String, Node>,
    pub users: Vec<User>,
    pub domains: Vec<Domain>,
    pub trust: Trust,
    pub domain_configuration: DomainConfigurationView,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Node {
    pub name: String,
    pub variant: String,
    pub is_live: bool,
    pub is_installation: bool,
    pub installation: Option<InstallationView>,
    pub installation_disks: Vec<Disk>,
    pub size: String,
    /// Which magnitudes the node's size reaches, one boolean each.
    pub size_at_least: MagnitudeAtLeast,
    pub trust: String,
    pub online: Option<bool>,
    pub keyboard: String,
    pub compressed_swap_memory_percent: Option<i64>,
    pub battery_power_policy: Option<BatteryPowerPolicyView>,
    pub machine: Machine,
    pub network: Network,
    pub keys: Keys,
    pub capabilities: Vec<Capability>,
    pub criome_domain_name: String,
    pub system: String,
    pub max_jobs: i64,
    pub build_cores: i64,
    pub is_fully_trusted: bool,
    pub is_remote_nix_builder: bool,
    pub is_dispatcher: bool,
    pub is_nix_cache: bool,
    pub is_git_server: bool,
    pub is_large_edge: bool,
    pub enable_network_manager: bool,
    pub has_base_public_keys: bool,
    pub nix_public_key_line: Option<String>,
    pub nix_cache_domain: Option<String>,
    /// The cluster's Git server name, `git.<cluster>.<suffix>`, on the node
    /// that serves it.
    pub git_server_domain: Option<String>,
    pub nix_url: Option<String>,
    pub behaves_as: BehavesAs,
    pub ssh_public_key_line: String,
    pub builder_configs: Vec<BuilderConfig>,
    pub cache_urls: Vec<String>,
    pub ex_nodes_ssh_public_keys: Vec<String>,
    pub dispatchers_ssh_public_keys: Vec<String>,
    pub admin_ssh_public_keys: Vec<String>,
    pub image_exchange_public_keys: Vec<String>,
    pub fixed_location: Option<FixedLocationView>,
    /// Authored free-space watermarks. No policy is projected when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headroom: Option<HeadroomView>,
    /// The authored memory ceiling. CriomOS applies its default when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_ceiling: Option<MemoryCeilingView>,
    /// Authored battery care. No care is projected when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battery_care: Option<BatteryCareView>,
    /// The session to declare on a media center node.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_center: Option<MediaCenterView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_decoders: Option<VideoDecoders>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work_memory_budget: Option<WorkMemoryBudgetView>,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkMemoryBudgetView {
    pub shared_percent: i64,
    pub job_percent: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marked_job_max_percent: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery_percent: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_max: Option<i64>,
    pub ssh_accounts: BTreeMap<String, Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outside_commands: Option<Vec<String>>,
}

/// Decoder flags are read directly by CriomOS; the MPEG-2 key is mpv's name.
#[derive(
    rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, Default, PartialEq, Serialize,
)]
pub struct VideoDecoders {
    pub av1: bool,
    pub h264: bool,
    pub hevc: bool,
    pub mjpeg: bool,
    pub mpeg2video: bool,
    pub vc1: bool,
    pub vp8: bool,
    pub vp9: bool,
}

/// Which magnitudes a size reaches: `large` is true for a Large or a Max
/// size. Zero reaches none.
#[derive(
    rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, Default, PartialEq, Serialize,
)]
#[serde(rename_all = "camelCase")]
pub struct MagnitudeAtLeast {
    pub min: bool,
    pub medium: bool,
    pub large: bool,
    pub max: bool,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryCeilingView {
    /// The percent of memory and of swap all that the users run may take.
    pub user_share: i64,
    /// The percent the system's services may take.
    pub system_share: i64,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryCareView {
    /// Charging resumes below this percent.
    pub resume: i64,
    /// Charging stops at this percent.
    pub limit: i64,
    /// A charge goes to full when the last full charge is older than this
    /// many days.
    pub full_every: i64,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
pub struct HeadroomView {
    /// Start collecting below this many GiB of free space.
    pub low: i64,
    /// Aim to recover this many GiB of free space.
    pub high: i64,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryPowerPolicyView {
    pub low: i64,
    pub critical: i64,
    pub action: i64,
    pub critical_power_action: String,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FixedLocationView {
    pub latitude: f64,
    pub longitude: f64,
    pub altitude: f64,
    pub accuracy: f64,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallationView {
    pub bootloader: String,
    pub disks: Vec<Disk>,
    pub swap_devices: Vec<SwapDeviceView>,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
pub struct Disk {
    pub device: String,
    pub mount: String,
    pub fs_type: String,
    pub options: Vec<String>,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SwapDeviceView {
    pub device: String,
    pub size_mebibytes: Option<i64>,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Machine {
    pub kind: String,
    pub architecture: String,
    pub host: Option<String>,
    pub additional_hosts: Vec<String>,
    pub user: Option<String>,
    pub disk_gib: Option<i64>,
    pub hardware: HardwareView,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareView {
    pub cores: i64,
    pub model: Option<String>,
    pub motherboard: Option<String>,
    pub chip_generation: Option<i64>,
    pub ram_gib: Option<i64>,
    pub location: Option<String>,
}

/// What a node is, one boolean each: every capability of the node under its
/// own name, and the machine facts `bareMetal`, `virtualMachine` and `iso`.
#[derive(
    rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, Default, PartialEq, Serialize,
)]
#[serde(rename_all = "camelCase")]
pub struct BehavesAs {
    pub center: bool,
    pub router: bool,
    pub edge: bool,
    pub next_generation: bool,
    pub low_power: bool,
    pub bare_metal: bool,
    pub virtual_machine: bool,
    pub iso: bool,
    pub large_ai: bool,
    pub test_vm: bool,
    pub cloud_node: bool,
    pub battery_power_policy: bool,
    pub graphical: bool,
    pub vm_testing: bool,
    pub printing: bool,
    pub hardware_video: bool,
    pub nordvpn: bool,
    pub wifi_certificate: bool,
    pub tailnet_client: bool,
    pub tailnet_controller: bool,
    pub nix_builder: bool,
    pub nix_cache: bool,
    pub open_code_testing: bool,
    pub persona_development: bool,
    pub vm_host: bool,
    pub web_host: bool,
    pub usb_downlink: bool,
    pub git_server: bool,
    pub router_usb_parent_power_on: bool,
    pub preferred_wired_internet: bool,
    pub headroom: bool,
    pub memory_ceiling: bool,
    pub battery_care: bool,
    pub media_center: bool,
}

/// What a user has enabled on the viewpoint node, one boolean per user
/// capability; all false when the user has no entry for that node.
#[derive(
    rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, Default, PartialEq, Serialize,
)]
#[serde(rename_all = "camelCase")]
pub struct EnabledUserCapabilities {
    pub agent_stack: bool,
    pub codex_candidate: bool,
    pub stable_codex: bool,
    pub nexus_development: bool,
    pub usage_beat: bool,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuilderConfig {
    pub host_name: String,
    pub ssh_user: String,
    pub ssh_key: String,
    pub supported_features: Vec<String>,
    pub system: String,
    pub max_jobs: i64,
    pub public_host_key: String,
    pub public_host_key_line: String,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Network {
    pub link_local_ips: Vec<String>,
    pub node_ip: Option<String>,
    pub wireguard_public_key: Option<String>,
    pub wireguard_proxies: Vec<WireguardProxyView>,
    pub router_interfaces: Option<RouterInterfacesView>,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WireguardProxyView {
    pub public_key: String,
    pub endpoint: String,
    pub interface_ip: String,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RouterInterfacesView {
    pub wan: String,
    pub wlan: String,
    pub wlan_band: String,
    pub wlan_channel: i64,
    pub wlan_standard: String,
    pub wpa3_sae_password_reference: Option<String>,
    pub backup_wireless: Option<BackupWirelessView>,
    /// ISO 3166-1 alpha-2 regulatory country for the node's radios.
    pub country: String,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupWirelessView {
    pub interface: String,
    pub network_name: String,
    pub band: String,
    pub channel: i64,
    pub standard: String,
    pub password_reference: String,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Keys {
    pub ssh: String,
    pub nix: Option<String>,
    pub yggdrasil: Option<YggdrasilKeyView>,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YggdrasilKeyView {
    pub public_key: String,
    pub address: String,
    pub subnet: String,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Capability {
    BatteryPowerPolicy(BatteryPowerPolicyView),
    Graphical,
    Center,
    LargeAi,
    Router,
    Edge,
    NextGeneration,
    LowPower,
    TestVm,
    VmTesting {
        gpu_passthrough: bool,
        display: String,
        gpu: Option<String>,
    },
    CloudNode,
    Printing,
    HardwareVideo,
    Nordvpn,
    WifiCertificate,
    /// A tailnet member. `preauthKeyReference` names the sops secret holding
    /// this node's reusable Headscale preauth key.
    #[serde(rename_all = "camelCase")]
    TailnetClient {
        preauth_key_reference: String,
    },
    /// The tailnet control server. `certificateAuthority` is the base64 DER
    /// of the public cluster CA certificate every tailnet member trusts
    /// (absent until minted); the two references name the sops secrets
    /// holding the server's TLS certificate and private key.
    #[serde(rename_all = "camelCase")]
    TailnetController {
        certificate_authority: Option<String>,
        tls_certificate_reference: String,
        tls_key_reference: String,
    },
    NixBuilder {
        maximum_jobs: Option<i64>,
    },
    NixCache,
    /// The OpenCode testing server. `owner` is the user who runs the
    /// node's OpenCode server and owns its password secret.
    OpenCodeTesting {
        owner: String,
    },
    PersonaDevelopment {
        capabilities: Vec<String>,
    },
    VmHost {
        guest_subnet: String,
        kvm: String,
        maximum_guests: Option<i64>,
    },
    WebHost {
        sites: Vec<HostedSiteView>,
    },
    /// USB Ethernet downlinks propagate this node's Internet access: the
    /// integrated NIC is the uplink, every USB Ethernet NIC is a downlink,
    /// and `ipv4Network` is the IPv4 network served on the downlinks.
    #[serde(rename_all = "camelCase")]
    UsbDownlink {
        ipv4_network: String,
    },
    /// The cluster's Git server: serves Git over SSH, and
    /// `git.<cluster>.<suffix>` resolves to this node.
    GitServer,
    /// Keep runtime power enabled for one exactly identified physical USB
    /// parent on a router. Every string has passed Horizon's canonical value
    /// validation before it reaches a consumer.
    #[serde(rename_all = "camelCase")]
    RouterUsbParentPowerOn {
        devices: Vec<RouterUsbParentPowerIdentityView>,
    },
    /// Prefer this wired interface for default Internet routes and default
    /// DNS while retaining other active links as management and fallback.
    PreferredWiredInternet {
        interface: String,
    },
    Headroom(HeadroomView),
    MemoryCeiling(MemoryCeilingView),
    BatteryCare(BatteryCareView),
    MediaCenter {
        startup: String,
    },
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaCenterView {
    /// `Resident` or `Auxiliary`.
    pub startup: String,
    pub user_name: String,
    pub terminal: i64,
    pub home: String,
    pub media_directory: String,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RouterUsbParentPowerIdentityView {
    pub pci_controller_address: String,
    pub root_port: i64,
    pub usb_vendor_id: String,
    pub usb_product_id: String,
    pub usb_device_revision: String,
    pub usb_serial_number: String,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
pub struct HostedSiteView {
    pub domain: String,
    pub source: String,
    pub renderer: String,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub home: Option<String>,
    pub role: String,
    pub size: String,
    pub trust: String,
    pub keyboard: String,
    pub style: String,
    pub github_id: Option<String>,
    pub fast_repeat: Option<bool>,
    pub public_keys: Vec<UserPubKeyView>,
    pub synchronizations: Vec<SynchronizationView>,
    pub microphone_volume_setters: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub local_mounts: Vec<LocalMountView>,
    pub editor: Option<String>,
    pub text_size: Option<String>,
    pub has_public_key: bool,
    /// What this user runs on the viewpoint node: the capabilities of the
    /// entry whose node is the viewpoint, empty when there is none. Drives
    /// the CriomOS agent stack and codex-next candidate server.
    pub capabilities: Vec<String>,
    /// The same capabilities, one boolean each.
    pub has_enabled: EnabledUserCapabilities,
    /// Which magnitudes the user's size reaches.
    pub size_at_least: MagnitudeAtLeast,
    pub email_address: String,
    pub matrix_id: String,
    pub git_signing_key: Option<String>,
    pub use_colemak: bool,
    pub use_fast_repeat: bool,
    pub is_multimedia_dev: bool,
    pub is_code_dev: bool,
    pub preferred_editor: String,
    pub resolved_text_size: String,
    pub ssh_public_keys: Vec<String>,
    pub ssh_public_key: Option<String>,
    pub extra_groups: Vec<String>,
    pub enable_linger: bool,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalMountView {
    pub source: String,
    pub destination: String,
    pub writable: bool,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SynchronizationView {
    pub master: String,
    pub replica: String,
    pub tree: String,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserPubKeyView {
    pub node: String,
    pub ssh: String,
    pub keygrip: String,
    /// What this user runs on this entry's node, by variant name.
    pub capabilities: Vec<String>,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
pub struct Domain {
    pub name: String,
    pub provider: String,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Trust {
    pub cluster: String,
    pub clusters: Vec<TrustEntry>,
    pub nodes: Vec<TrustEntry>,
    pub users: Vec<TrustEntry>,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
pub struct TrustEntry {
    pub name: String,
    pub magnitude: String,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainConfigurationView {
    pub internal_suffix: String,
    pub public_cluster_domains: Vec<String>,
}
