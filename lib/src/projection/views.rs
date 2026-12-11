//! Authored values whose view follows from the value alone.

use super::names::Named;
use crate::*;

/// One authored value's projection into the portable view it determines by
/// itself — no cluster context, no way to refuse.
pub(crate) trait Projection {
    type View;

    fn project(&self) -> Self::View;
}

impl Projection for BatteryPowerPolicy {
    type View = BatteryPowerPolicyView;

    fn project(&self) -> BatteryPowerPolicyView {
        BatteryPowerPolicyView {
            low: self.low.0.0,
            critical: self.critical.0.0,
            action: self.action.0.0,
            critical_power_action: self.critical_power_action.name().to_owned(),
        }
    }
}

impl Projection for Headroom {
    type View = HeadroomView;

    fn project(&self) -> HeadroomView {
        HeadroomView {
            low: self.low_watermark.0.0,
            high: self.high_watermark.0.0,
        }
    }
}

impl Projection for MemoryCeiling {
    type View = MemoryCeilingView;

    fn project(&self) -> MemoryCeilingView {
        MemoryCeilingView {
            user_share: self.user_share.0.0,
            system_share: self.system_share.0.0,
        }
    }
}

impl Projection for BatteryCare {
    type View = BatteryCareView;

    fn project(&self) -> BatteryCareView {
        BatteryCareView {
            resume: self.resume.0.0,
            limit: self.limit.0.0,
            full_every: self.full_every.0.0,
        }
    }
}

impl Projection for MediaCenter {
    type View = MediaCenterView;

    fn project(&self) -> MediaCenterView {
        MediaCenterView {
            startup: self.media_center_startup.name().to_owned(),
        }
    }
}

impl Projection for DiskLayout {
    type View = Disk;

    fn project(&self) -> Disk {
        Disk {
            device: self.device_path.0.clone(),
            mount: self.mount_path.0.clone(),
            fs_type: self.fs_type.name().to_owned(),
            options: self.string_vector.clone(),
        }
    }
}

impl Projection for Hardware {
    type View = HardwareView;

    fn project(&self) -> HardwareView {
        HardwareView {
            cores: self.integer,
            model: self.model_name_option.as_ref().map(|model| model.0.clone()),
            motherboard: None,
            chip_generation: self.first_integer_option,
            ram_gib: self.second_integer_option,
            location: self
                .location_option
                .as_ref()
                .map(|location| location.0.clone()),
        }
    }
}

impl Projection for NodeNetwork {
    type View = Network;

    fn project(&self) -> Network {
        Network {
            link_local_ips: self
                .link_local_ip_vector
                .iter()
                .map(|address| address.0.clone())
                .collect(),
            node_ip: self.node_ip_option.as_ref().map(|ip| ip.0.clone()),
            wireguard_public_key: self
                .wireguard_pub_key_option
                .as_ref()
                .map(|key| key.0.clone()),
            wireguard_proxies: self
                .wireguard_proxy_vector
                .iter()
                .map(|proxy| WireguardProxyView {
                    public_key: proxy.wireguard_pub_key.0.clone(),
                    endpoint: proxy.string.clone(),
                    interface_ip: proxy.node_ip.0.clone(),
                })
                .collect(),
            router_interfaces: self
                .router_interfaces_option
                .as_ref()
                .map(Projection::project),
        }
    }
}

impl Projection for RouterInterfaces {
    type View = RouterInterfacesView;

    fn project(&self) -> RouterInterfacesView {
        RouterInterfacesView {
            wan: self.first_interface.0.clone(),
            wlan: self.second_interface.0.clone(),
            wlan_band: self.wlan_band.name().into(),
            wlan_channel: self.integer,
            wlan_standard: self.wlan_standard.name().into(),
            wpa3_sae_password_reference: self
                .secret_reference_option
                .as_ref()
                .map(|reference| reference.secret_name.0.clone()),
            backup_wireless: self.backup_wireless_option.as_ref().map(|backup| {
                BackupWirelessView {
                    interface: backup.interface.0.clone(),
                    network_name: backup.wireless_network_name.0.clone(),
                    band: backup.wlan_band.name().into(),
                    channel: backup.integer,
                    standard: backup.wlan_standard.name().into(),
                    password_reference: backup.secret_reference.secret_name.0.clone(),
                }
            }),
            country: self.country_code.0.clone(),
        }
    }
}

impl Projection for NodeKeys {
    type View = Keys;

    fn project(&self) -> Keys {
        Keys {
            ssh: self.ssh_pub_key.0.clone(),
            nix: self.nix_pub_key_option.as_ref().map(|key| key.0.clone()),
            yggdrasil: self
                .yggdrasil_key_option
                .as_ref()
                .map(|key| YggdrasilKeyView {
                    public_key: key.ygg_pub_key.0.clone(),
                    address: key.ygg_address.0.clone(),
                    subnet: key.ygg_subnet.0.clone(),
                }),
        }
    }
}

impl Projection for NodeCapability {
    type View = Capability;

    fn project(&self) -> Capability {
        match self {
            NodeCapability::BatteryPowerPolicy(policy) => {
                Capability::BatteryPowerPolicy(policy.project())
            }
            NodeCapability::Graphical(_) => Capability::Graphical,
            NodeCapability::Center(_) => Capability::Center,
            NodeCapability::LargeAi(_) => Capability::LargeAi,
            NodeCapability::Router(_) => Capability::Router,
            NodeCapability::Edge(_) => Capability::Edge,
            NodeCapability::NextGeneration(_) => Capability::NextGeneration,
            NodeCapability::LowPower(_) => Capability::LowPower,
            NodeCapability::TestVm(_) => Capability::TestVm,
            NodeCapability::VmTesting(data) => Capability::VmTesting {
                gpu_passthrough: data.boolean,
                display: data.string.clone(),
                gpu: data.string_option.clone(),
            },
            NodeCapability::CloudNode(_) => Capability::CloudNode,
            NodeCapability::Printing(_) => Capability::Printing,
            NodeCapability::HardwareVideo(_) => Capability::HardwareVideo,
            NodeCapability::Nordvpn(_) => Capability::Nordvpn,
            NodeCapability::WifiCertificate(_) => Capability::WifiCertificate,
            NodeCapability::TailnetClient(preauth_key) => Capability::TailnetClient {
                preauth_key_reference: preauth_key.secret_name.0.clone(),
            },
            NodeCapability::TailnetController(data) => Capability::TailnetController {
                certificate_authority: data
                    .certificate_authority_option
                    .as_ref()
                    .map(|authority| authority.0.clone()),
                tls_certificate_reference: data.tls_certificate_reference.secret_name.0.clone(),
                tls_key_reference: data.tls_key_reference.secret_name.0.clone(),
            },
            NodeCapability::NixBuilder(maximum_jobs) => Capability::NixBuilder {
                maximum_jobs: *maximum_jobs,
            },
            NodeCapability::NixCache(_) => Capability::NixCache,
            NodeCapability::GitServer(_) => Capability::GitServer,
            NodeCapability::OpenCodeTesting(owner) => Capability::OpenCodeTesting {
                owner: owner.0.clone(),
            },
            NodeCapability::PersonaDevelopment(values) => Capability::PersonaDevelopment {
                capabilities: values.iter().map(|value| value.name().to_owned()).collect(),
            },
            NodeCapability::VmHost(data) => Capability::VmHost {
                guest_subnet: data.tap_subnet.0.clone(),
                kvm: data.kvm_availability.name().into(),
                maximum_guests: data.integer_option,
            },
            NodeCapability::WebHost(sites) => Capability::WebHost {
                sites: sites
                    .iter()
                    .map(|site| HostedSiteView {
                        domain: site.served_domain.0.clone(),
                        source: site.site_source.0.clone(),
                        renderer: site.site_renderer.name().into(),
                    })
                    .collect(),
            },
            NodeCapability::UsbDownlink(data) => Capability::UsbDownlink {
                ipv4_network: data.ipv4_cidr.0.clone(),
            },
            NodeCapability::RouterUsbParentPowerOn(data) => Capability::RouterUsbParentPowerOn {
                devices: data
                    .iter()
                    .map(|identity| RouterUsbParentPowerIdentityView {
                        pci_controller_address: identity.pci_controller_address.0.clone(),
                        root_port: identity.integer,
                        usb_vendor_id: identity.usb_vendor_id.0.clone(),
                        usb_product_id: identity.usb_product_id.0.clone(),
                        usb_device_revision: identity.usb_device_revision.0.clone(),
                        usb_serial_number: identity.usb_serial_number.0.clone(),
                    })
                    .collect(),
            },
            NodeCapability::PreferredWiredInternet(interface) => {
                Capability::PreferredWiredInternet {
                    interface: interface.0.clone(),
                }
            }
            NodeCapability::Headroom(policy) => Capability::Headroom(policy.project()),
            NodeCapability::MemoryCeiling(ceiling) => Capability::MemoryCeiling(ceiling.project()),
            NodeCapability::BatteryCare(care) => Capability::BatteryCare(care.project()),
            NodeCapability::MediaCenter(center) => Capability::MediaCenter(center.project()),
        }
    }
}

impl Projection for DomainDefinition {
    type View = Domain;

    fn project(&self) -> Domain {
        Domain {
            name: self.domain_name.0.clone(),
            provider: self.domain_provider.name().into(),
        }
    }
}

impl Projection for ClusterTrust {
    type View = Trust;

    fn project(&self) -> Trust {
        Trust {
            cluster: self.magnitude.name().into(),
            clusters: self
                .cluster_trust_entry_vector
                .iter()
                .map(|entry| TrustEntry {
                    name: entry.cluster_name.0.clone(),
                    magnitude: entry.magnitude.name().into(),
                })
                .collect(),
            nodes: self
                .node_trust_entry_vector
                .iter()
                .map(|entry| TrustEntry {
                    name: entry.node_name.0.clone(),
                    magnitude: entry.magnitude.name().into(),
                })
                .collect(),
            users: self
                .user_trust_entry_vector
                .iter()
                .map(|entry| TrustEntry {
                    name: entry.user_name.0.clone(),
                    magnitude: entry.magnitude.name().into(),
                })
                .collect(),
        }
    }
}
