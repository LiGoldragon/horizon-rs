//! A machine's hardware requirements, chosen from the library in its proposal.
//! The source of the selection (processor, product, variant or part) stays in
//! the library; each consumer sees the fact named for its own effect.
use crate::*;
use serde::Serialize;

#[derive(
    rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, Default, PartialEq, Serialize,
)]
pub struct WakeSuppression {
    pub acpi: Vec<String>,
    pub pci: Vec<String>,
    pub ethernet: Vec<String>,
}

trait ApplyingFix {
    fn apply(&self, needs: &mut HardwareRequirements);
}

macro_rules! hardware_requirements {
    ($($fix:ident => $field:ident),+ $(,)?) => {
        #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, Default, PartialEq, Serialize)]
        #[serde(rename_all = "camelCase")]
        pub struct HardwareRequirements {
            $(pub $field: bool,)+
            pub suppresses_spurious_wake: bool,
            pub wake_suppression: WakeSuppression,
        }
        impl ApplyingFix for HardwareFix {
            fn apply(&self, needs: &mut HardwareRequirements) {
                match self {
                    $(Self::$fix => needs.$field = true,)+
                    Self::SuppressesSpuriousWake(sources) => {
                        needs.suppresses_spurious_wake = true;
                        needs.wake_suppression.acpi.extend_from_slice(&sources.acpi.0);
                        needs.wake_suppression.pci.extend_from_slice(&sources.pci.0);
                        needs.wake_suppression.ethernet.extend_from_slice(&sources.ethernet.0);
                    }
                }
            }
        }
    };
}
hardware_requirements! {
    NeedsIntelMicrocode => needs_intel_microcode,
    UsesIntelTools => uses_intel_tools,
    NeedsAcpiCall => needs_acpi_call,
    UsesThinkpadFanControl => uses_thinkpad_fan_control,
    NeedsThinkpadThermalGuard => needs_thinkpad_thermal_guard,
    NeedsIntelThrottlingFix => needs_intel_throttling_fix,
    NeedsSofFirmware => needs_sof_firmware,
    NeedsLinuxFirmware => needs_linux_firmware,
    NeedsRaspberryPiWirelessFirmware => needs_raspberry_pi_wireless_firmware,
    LoadsNvme => loads_nvme,
    LoadsMt7925e => loads_mt7925e,
    LoadsThunderbolt => loads_thunderbolt,
    LoadsSdMod => loads_sd_mod,
    LoadsI915 => loads_i915,
    LoadsUsbStorage => loads_usb_storage,
    LoadsRtsxPciSdmmc => loads_rtsx_pci_sdmmc,
    UsesAmdGpuDriver => uses_amd_gpu_driver,
    DisablesAmdComputeWaveSaveRestore => disables_amd_compute_wave_save_restore,
    NeedsAmdGpuRecovery => needs_amd_gpu_recovery,
    NeedsAmdPanelWorkaround => needs_amd_panel_workaround,
    UsesIntelVaapiDriver => uses_intel_vaapi_driver,
    UsesIntelMediaDriver => uses_intel_media_driver,
    NeedsVplRuntime => needs_vpl_runtime,
    DisablesThinkpadPowerLed => disables_thinkpad_power_led,
    NeedsMhiBlacklisted => needs_mhi_blacklisted,
    NeedsIpu6Blacklisted => needs_ipu6_blacklisted,
    DisablesAuxMultiplexing => disables_aux_multiplexing,
    DisablesEcWakeup => disables_ec_wakeup,
    NeedsAcpiGpe6dMasked => needs_acpi_gpe6d_masked,
    ReservesDmaMemory => reserves_dma_memory,
    EnablesSerialAndDisplayConsoles => enables_serial_and_display_consoles,
    EnablesDeviceTreeAudio => enables_device_tree_audio,
    DisablesXhciPciWake => disables_xhci_pci_wake,
    HibernatesOnBattery => hibernates_on_battery,
    EnablesSoundServer => enables_sound_server,
}

struct InstalledHardware<'a> {
    identity: Option<&'a ModelIdentity>,
    processor: Option<&'a ProcessorFamily>,
    parts: &'a [HardwarePart],
    generation: Option<i64>,
    capabilities: &'a [NodeCapability],
}

trait HardwareMatching {
    fn matches(&self, hardware: &InstalledHardware<'_>) -> bool;
}
impl HardwareMatching for HardwareCriterion {
    fn matches(&self, hardware: &InstalledHardware<'_>) -> bool {
        let identity = hardware.identity;
        match self {
            Self::Processor(family) => hardware.processor == Some(family),
            Self::Model(model) => identity.is_some_and(|id| &id.product_model == model),
            Self::Variant(variant) => identity.is_some_and(|id| {
                id.product_model == variant.product_model
                    && id.product_variant_option.as_ref() == Some(&variant.product_variant)
            }),
            Self::Part(part) => hardware.parts.contains(part),
            Self::SinceGeneration(first) => {
                hardware.generation.is_some_and(|actual| actual >= first.0)
            }
            Self::HardwareVideo => hardware
                .capabilities
                .iter()
                .any(|c| matches!(c, NodeCapability::HardwareVideo(_))),
        }
    }
}

/// Looks up only declared metal hardware. An unknown model retains its
/// authored machine facts; this projection neither probes nor invents parts.
pub trait HardwareLookup {
    fn requirements(&self, definition: &NodeDefinition) -> Result<HardwareRequirements, Error>;
}
impl HardwareLookup for HardwareLibrary {
    fn requirements(&self, definition: &NodeDefinition) -> Result<HardwareRequirements, Error> {
        let mut needs = HardwareRequirements::default();
        let MachineDefinition::Metal(metal) = &definition.machine_definition else {
            return Ok(needs);
        };
        let mut identities = self
            .model_identity_vector
            .iter()
            .filter(|row| Some(&row.model_name) == metal.hardware.model_name_option.as_ref());
        let identity = if let Some(first) = identities.next() {
            Some(
                std::iter::once(first)
                    .chain(identities)
                    .find(|row| row.architecture == metal.architecture)
                    .ok_or_else(|| Error::HardwareArchitectureConflict {
                        node: definition.node_name.0.clone(),
                        model: first.model_name.0.clone(),
                        declared: metal.architecture.clone(),
                    })?,
            )
        } else {
            None
        };
        let declared = metal.hardware.processor_family_option.as_ref();
        let catalogued = identity.and_then(|row| row.processor_family_option.as_ref());
        if let (Some(declared), Some(catalogued)) = (declared, catalogued)
            && declared != catalogued
        {
            return Err(Error::HardwareProcessorConflict {
                node: definition.node_name.0.clone(),
                declared: declared.clone(),
                catalogued: catalogued.clone(),
            });
        }
        let hardware = InstalledHardware {
            identity,
            processor: declared.or(catalogued),
            parts: &metal.hardware.hardware_part_vector,
            generation: metal.hardware.first_integer_option,
            capabilities: &definition.capabilities.0,
        };
        for rule in &self.hardware_rule_vector {
            if rule
                .hardware_criterion_vector
                .iter()
                .all(|criterion| criterion.matches(&hardware))
            {
                for fix in &rule.hardware_fix_vector {
                    fix.apply(&mut needs);
                }
            }
        }
        Ok(needs)
    }
}

pub(crate) trait HardwareIdentities {
    fn validate_identities(&self) -> Result<(), Error>;
}

impl HardwareIdentities for HardwareLibrary {
    fn validate_identities(&self) -> Result<(), Error> {
        let mut models = std::collections::HashSet::new();
        for identity in &self.model_identity_vector {
            if !models.insert((&identity.model_name, &identity.architecture)) {
                return Err(Error::DuplicateHardwareModel {
                    model: identity.model_name.0.clone(),
                    architecture: identity.architecture.clone(),
                });
            }
        }
        Ok(())
    }
}
