//! The nodes of a cluster: catalogued by name, validated, and projected.

use std::collections::BTreeMap;

use datom_codec::Decimating;

use super::error::Error;
use super::names::{MagnitudeName, Named};
use super::views::Projection;
use crate::*;

/// The nodes of one resolved cluster, by node name.
pub type NodeDefinitions = BTreeMap<String, NodeDefinition>;

/// An authored run of node definitions, read as a catalogue keyed by name.
pub(crate) trait NodeCatalogue {
    /// Keys every definition by its own name, refusing a repeated name with
    /// the caller's error for that catalogue.
    fn catalogue(&self, duplicate: fn(String) -> Error) -> Result<NodeDefinitions, Error>;
}

impl NodeCatalogue for [NodeDefinition] {
    fn catalogue(&self, duplicate: fn(String) -> Error) -> Result<NodeDefinitions, Error> {
        let mut nodes = NodeDefinitions::new();
        for definition in self {
            let name = definition.node_name.0.clone();
            if nodes.insert(name.clone(), definition.clone()).is_some() {
                return Err(duplicate(name));
            }
        }
        Ok(nodes)
    }
}

/// The whole set of a cluster's nodes, whose facts only hold against each
/// other: a virtual machine's architecture is its hosts', and a tailnet has
/// at most one controller.
pub(crate) trait NodeGraph {
    /// The architecture a node runs, inherited through its hosts when it is a
    /// virtual machine.
    fn architecture(&self, name: &str) -> Result<Architecture, Error>;

    /// Refuses a cluster whose every node cannot be given an architecture.
    fn validate_machines(&self) -> Result<(), Error>;

    /// Refuses a cluster naming more than one tailnet controller.
    fn validate_tailnet_controller(&self) -> Result<(), Error>;

    /// Refuses duplicate policies or percentages outside their strict descending range.
    fn validate_battery_power_policies(&self) -> Result<(), Error>;

    /// Refuses duplicate or nonpositive/nonascending free-space watermarks.
    fn validate_headroom(&self) -> Result<(), Error>;

    /// Refuses a duplicate memory ceiling, a share outside 1..=99, or shares
    /// that leave the kernel no reserve.
    fn validate_memory_ceiling(&self) -> Result<(), Error>;

    /// Refuses duplicate battery care, levels out of order or above 100, or a
    /// calibration period under one day.
    fn validate_battery_care(&self) -> Result<(), Error>;

    /// Refuses more than one media-center startup policy on a node.
    fn validate_media_center(&self) -> Result<(), Error>;

    fn validate_router_usb_parent_power_on(&self) -> Result<(), Error>;
    fn validate_preferred_wired_internet(&self) -> Result<(), Error>;
    fn valid_lower_hex_word(value: &str) -> bool;
    fn valid_pci_controller_address(value: &str) -> bool;
    fn valid_usb_serial_number(value: &str) -> bool;
    fn valid_linux_interface_name(value: &str) -> bool;
}

impl NodeGraph for NodeDefinitions {
    fn architecture(&self, name: &str) -> Result<Architecture, Error> {
        let definition = self.get(name).ok_or_else(|| Error::UnknownVmHost {
            node: name.to_owned(),
            host: name.to_owned(),
        })?;
        let cluster = match &definition.machine_definition {
            MachineDefinition::Metal(data) => return Ok(data.architecture.clone()),
            MachineDefinition::VirtualMachine(data) => match &data.virtual_machine_host {
                VirtualMachineHost::External(external) => {
                    return Ok(external.architecture.clone());
                }
                VirtualMachineHost::Cluster(cluster) => cluster,
            },
        };
        let mut hosts = vec![cluster.node_name.0.clone()];
        hosts.extend(cluster.node_name_vector.iter().map(|host| host.0.clone()));
        let mut host_architecture = None;
        for host in hosts {
            let Some(host_definition) = self.get(&host) else {
                return Err(Error::UnknownVmHost {
                    node: name.to_owned(),
                    host,
                });
            };
            let observed = match &host_definition.machine_definition {
                MachineDefinition::Metal(data) => data.architecture.clone(),
                MachineDefinition::VirtualMachine(data) => match &data.virtual_machine_host {
                    VirtualMachineHost::External(external) => external.architecture.clone(),
                    VirtualMachineHost::Cluster(host) => host
                        .architecture_option
                        .clone()
                        .ok_or_else(|| Error::VmHostArchitecture {
                            node: name.to_owned(),
                        })?,
                },
            };
            if host_architecture
                .as_ref()
                .is_some_and(|expected| expected != &observed)
            {
                return Err(Error::VmHostArchitecture {
                    node: name.to_owned(),
                });
            }
            host_architecture = Some(observed);
        }
        let inherited = host_architecture.expect("cluster VM has a primary host");
        if cluster
            .architecture_option
            .as_ref()
            .is_some_and(|declared| declared != &inherited)
        {
            return Err(Error::VmHostArchitecture {
                node: name.to_owned(),
            });
        }
        Ok(cluster.architecture_option.clone().unwrap_or(inherited))
    }

    fn validate_machines(&self) -> Result<(), Error> {
        for name in self.keys() {
            self.architecture(name)?;
        }
        Ok(())
    }

    fn validate_tailnet_controller(&self) -> Result<(), Error> {
        let mut controllers = self.iter().filter(|(_, node)| {
            node.capabilities
                .0
                .iter()
                .any(|capability| matches!(capability, NodeCapability::TailnetController(_)))
        });
        let Some((first, _)) = controllers.next() else {
            return Ok(());
        };
        if let Some((second, _)) = controllers.next() {
            return Err(Error::MultipleTailnetControllers {
                first: first.clone(),
                second: second.clone(),
            });
        }
        Ok(())
    }

    fn validate_battery_power_policies(&self) -> Result<(), Error> {
        for (name, node) in self {
            let mut policies =
                node.capabilities
                    .0
                    .iter()
                    .filter_map(|capability| match capability {
                        NodeCapability::BatteryPowerPolicy(policy) => Some(policy),
                        _ => None,
                    });
            if let Some(policy) = policies.next()
                && (policies.next().is_some()
                    || !(0..=100).contains(&policy.low.0.0)
                    || !(0..=100).contains(&policy.critical.0.0)
                    || !(0..=100).contains(&policy.action.0.0)
                    || policy.low.0.0 <= policy.critical.0.0
                    || policy.critical.0.0 <= policy.action.0.0)
            {
                return Err(Error::InvalidBatteryPowerPolicy { node: name.clone() });
            }
        }
        Ok(())
    }

    fn validate_headroom(&self) -> Result<(), Error> {
        for (name, node) in self {
            let mut policies =
                node.capabilities
                    .0
                    .iter()
                    .filter_map(|capability| match capability {
                        NodeCapability::Headroom(policy) => Some(policy),
                        _ => None,
                    });
            if let Some(policy) = policies.next()
                && (policies.next().is_some()
                    || policy.low_watermark.0.0 <= 0
                    || policy.low_watermark.0.0 >= policy.high_watermark.0.0)
            {
                return Err(Error::InvalidHeadroom { node: name.clone() });
            }
        }
        Ok(())
    }

    fn validate_memory_ceiling(&self) -> Result<(), Error> {
        for (name, node) in self {
            let mut ceilings =
                node.capabilities
                    .0
                    .iter()
                    .filter_map(|capability| match capability {
                        NodeCapability::MemoryCeiling(ceiling) => Some(ceiling),
                        _ => None,
                    });
            if let Some(ceiling) = ceilings.next()
                && (ceilings.next().is_some()
                    || !(1..=99).contains(&ceiling.user_share.0.0)
                    || !(1..=99).contains(&ceiling.system_share.0.0)
                    || ceiling.user_share.0.0 + ceiling.system_share.0.0 >= 100)
            {
                return Err(Error::InvalidMemoryCeiling { node: name.clone() });
            }
        }
        Ok(())
    }

    fn validate_battery_care(&self) -> Result<(), Error> {
        for (name, node) in self {
            let mut cares = node
                .capabilities
                .0
                .iter()
                .filter_map(|capability| match capability {
                    NodeCapability::BatteryCare(care) => Some(care),
                    _ => None,
                });
            if let Some(care) = cares.next()
                && (cares.next().is_some()
                    || care.resume.0.0 <= 0
                    || care.resume.0.0 >= care.limit.0.0
                    || care.limit.0.0 > 100
                    || care.full_every.0.0 < 1)
            {
                return Err(Error::InvalidBatteryCare { node: name.clone() });
            }
        }
        Ok(())
    }

    fn validate_media_center(&self) -> Result<(), Error> {
        for (name, node) in self {
            let mut centers = node
                .capabilities
                .0
                .iter()
                .filter(|capability| matches!(capability, NodeCapability::MediaCenter(_)));
            if centers.next().is_some() && centers.next().is_some() {
                return Err(Error::DuplicateMediaCenter { node: name.clone() });
            }
        }
        Ok(())
    }

    fn validate_router_usb_parent_power_on(&self) -> Result<(), Error> {
        for (name, node) in self {
            let is_router = node
                .capabilities
                .0
                .iter()
                .any(|capability| matches!(capability, NodeCapability::Router(_)));
            let mut policies =
                node.capabilities
                    .0
                    .iter()
                    .filter_map(|capability| match capability {
                        NodeCapability::RouterUsbParentPowerOn(policy) => Some(policy),
                        _ => None,
                    });
            let Some(policy) = policies.next() else {
                continue;
            };
            let valid = is_router
                && policies.next().is_none()
                && !policy.is_empty()
                && policy.iter().all(|identity| {
                    Self::valid_pci_controller_address(&identity.pci_controller_address.0)
                        && (1..=255).contains(&identity.integer)
                        && Self::valid_lower_hex_word(&identity.usb_vendor_id.0)
                        && Self::valid_lower_hex_word(&identity.usb_product_id.0)
                        && Self::valid_lower_hex_word(&identity.usb_device_revision.0)
                        && Self::valid_usb_serial_number(&identity.usb_serial_number.0)
                });
            if !valid {
                return Err(Error::InvalidRouterUsbParentPowerOn { node: name.clone() });
            }
        }
        Ok(())
    }

    fn validate_preferred_wired_internet(&self) -> Result<(), Error> {
        for (name, node) in self {
            let mut interfaces =
                node.capabilities
                    .0
                    .iter()
                    .filter_map(|capability| match capability {
                        NodeCapability::PreferredWiredInternet(interface) => Some(interface),
                        _ => None,
                    });
            let Some(interface) = interfaces.next() else {
                continue;
            };
            if interfaces.next().is_some() || !Self::valid_linux_interface_name(&interface.0) {
                return Err(Error::InvalidPreferredWiredInternet { node: name.clone() });
            }
        }
        Ok(())
    }

    fn valid_lower_hex_word(value: &str) -> bool {
        value.len() == 4
            && value
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    }

    fn valid_pci_controller_address(value: &str) -> bool {
        let bytes = value.as_bytes();
        bytes.len() == 12
            && bytes[4] == b':'
            && bytes[7] == b':'
            && bytes[10] == b'.'
            && bytes.iter().enumerate().all(|(index, byte)| {
                matches!(index, 4 | 7 | 10) || byte.is_ascii_digit() || (b'a'..=b'f').contains(byte)
            })
            && matches!(bytes[11], b'0'..=b'7')
    }

    fn valid_usb_serial_number(value: &str) -> bool {
        !value.is_empty()
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
    }

    fn valid_linux_interface_name(value: &str) -> bool {
        !value.is_empty()
            && value.len() <= 15
            && !matches!(value, "." | "..")
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
    }
}

/// A machine whose view needs the cluster it sits in, because its
/// architecture is resolved through its hosts.
pub(crate) trait MachineProjection {
    /// `node` names the node this machine belongs to.
    fn project_in(&self, node: &str, nodes: &NodeDefinitions) -> Result<Machine, Error>;
}

impl MachineProjection for MachineDefinition {
    fn project_in(&self, node: &str, nodes: &NodeDefinitions) -> Result<Machine, Error> {
        let architecture = nodes.architecture(node)?.name().into();
        match self {
            MachineDefinition::Metal(data) => Ok(Machine {
                kind: "Metal".into(),
                architecture,
                host: None,
                additional_hosts: vec![],
                user: None,
                disk_gib: None,
                hardware: data.hardware.project(),
            }),
            MachineDefinition::VirtualMachine(data) => {
                let (host, additional_hosts, user) = match &data.virtual_machine_host {
                    VirtualMachineHost::Cluster(cluster) => (
                        Some(cluster.node_name.0.clone()),
                        cluster
                            .node_name_vector
                            .iter()
                            .map(|host| host.0.clone())
                            .collect(),
                        cluster.user_name_option.as_ref().map(|user| user.0.clone()),
                    ),
                    VirtualMachineHost::External(external) => {
                        (Some(external.string.clone()), Vec::new(), None)
                    }
                };
                Ok(Machine {
                    kind: "VirtualMachine".into(),
                    architecture,
                    host,
                    additional_hosts,
                    user,
                    disk_gib: data.integer_option,
                    hardware: data.hardware.project(),
                })
            }
        }
    }
}

/// A node whose view needs the cluster it sits in.
pub(crate) trait NodeProjection {
    /// The node's own facts as a view; cluster-relative facts stay empty
    /// until [`super::viewpoint::NodeDeriving::derive`] fills them.
    fn project_in(&self, nodes: &NodeDefinitions, library: &HardwareLibrary)
    -> Result<Node, Error>;
}

impl NodeProjection for NodeDefinition {
    fn project_in(
        &self,
        nodes: &NodeDefinitions,
        library: &HardwareLibrary,
    ) -> Result<Node, Error> {
        let (variant, installation) = match &self.node_variant {
            NodeVariant::Live(_) => ("Live".to_owned(), None),
            NodeVariant::Installation(value) => (
                "Installation".to_owned(),
                Some(InstallationView {
                    resume: value
                        .resume_target_option
                        .as_ref()
                        .map(|target| ResumeView {
                            device: target.device_path.0.clone(),
                            swap_file_offset: target
                                .resume_offset_option
                                .as_ref()
                                .map(|offset| offset.0),
                        }),
                    bootloader: value.bootloader.name().to_owned(),
                    disks: value
                        .disk_layout_vector
                        .iter()
                        .map(Projection::project)
                        .collect(),
                    swap_devices: value
                        .swap_device_vector
                        .iter()
                        .map(|swap| SwapDeviceView {
                            device: swap.device_path.0.clone(),
                            size_mebibytes: swap.integer_option,
                        })
                        .collect(),
                }),
            ),
        };
        let installation_disks = installation
            .as_ref()
            .map_or_else(Vec::new, |value| value.disks.clone());
        let capabilities: Vec<Capability> = self
            .capabilities
            .0
            .iter()
            .map(Projection::project)
            .collect();
        let headroom = capabilities.iter().find_map(|capability| match capability {
            Capability::Headroom(policy) => Some(policy.clone()),
            _ => None,
        });
        let memory_ceiling = capabilities.iter().find_map(|capability| match capability {
            Capability::MemoryCeiling(ceiling) => Some(ceiling.clone()),
            _ => None,
        });
        let battery_care = capabilities.iter().find_map(|capability| match capability {
            Capability::BatteryCare(care) => Some(care.clone()),
            _ => None,
        });
        let size = self.first_magnitude.name();
        Ok(Node {
            hardware_requirements: library.requirements(self)?,
            is_dedicated_nix_builder: false,
            name: self.node_name.0.clone(),
            is_live: installation.is_none(),
            is_installation: installation.is_some(),
            variant,
            installation,
            installation_disks,
            size: size.to_owned(),
            size_at_least: size.at_least(),
            trust: self.second_magnitude.name().to_owned(),
            online: self.boolean_option,
            keyboard: self.node_environment.keyboard.name().to_owned(),
            compressed_swap_memory_percent: self
                .node_environment
                .compressed_swap_option
                .as_ref()
                .map(|value| value.integer),
            battery_power_policy: self.capabilities.0.iter().find_map(
                |capability| match capability {
                    NodeCapability::BatteryPowerPolicy(policy) => Some(policy.project()),
                    _ => None,
                },
            ),
            machine: self
                .machine_definition
                .project_in(&self.node_name.0, nodes)?,
            network: self.node_network.project(),
            keys: self.node_keys.project(),
            capabilities,
            criome_domain_name: String::new(),
            system: String::new(),
            max_jobs: 0,
            build_cores: 0,
            is_fully_trusted: false,
            is_remote_nix_builder: false,
            is_dispatcher: false,
            is_nix_cache: false,
            is_git_server: false,
            is_large_edge: false,
            enable_network_manager: false,
            has_base_public_keys: false,
            nix_public_key_line: None,
            nix_cache_domain: None,
            git_server_domain: None,
            nix_url: None,
            behaves_as: BehavesAs::default(),
            ssh_public_key_line: String::new(),
            builder_configs: Vec::new(),
            cache_urls: Vec::new(),
            ex_nodes_ssh_public_keys: Vec::new(),
            dispatchers_ssh_public_keys: Vec::new(),
            admin_ssh_public_keys: Vec::new(),
            image_exchange_public_keys: Vec::new(),
            fixed_location: self
                .fixed_location_option
                .as_ref()
                // A `Decimal` is finite by construction, so widening it back to
                // the `f64` the serialized view carries cannot produce a value
                // the view could not hold.
                .map(|value| FixedLocationView {
                    latitude: value.first_decimal.float(),
                    longitude: value.second_decimal.float(),
                    altitude: value.third_decimal.float(),
                    accuracy: value.fourth_decimal.float(),
                }),
            headroom,
            memory_ceiling,
            battery_care,
        })
    }
}
