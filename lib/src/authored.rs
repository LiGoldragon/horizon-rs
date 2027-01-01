//! The authored Horizon carries projection facts beside the original archive.
//! Matrix and startup configuration still use the original types.

use std::collections::BTreeMap;

use crate::{
    AddedParts, ClusterDefinition, Composing, Error, HardwareCapability, HardwareData,
    HardwareIdentity, Horizon, HorizonConfiguration, HorizonDefinition, Node, Projecting,
    VideoDecoders, WorkMemoryBudgets,
};

#[cfg(feature = "datom")]
mod text;
mod work;
use work::ValidatingBudgets;

type NodeParts = BTreeMap<String, AddedParts>;

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct AuthoredHorizonConfiguration {
    pub configuration: HorizonConfiguration,
    hardware: Option<HardwareData>,
    added_parts: NodeParts,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct AuthoredClusterDefinition {
    pub cluster: ClusterDefinition,
    work_memory_budgets: Option<WorkMemoryBudgets>,
    added_parts: NodeParts,
}

#[derive(
    rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, Default, PartialEq, Eq, Hash,
)]
struct ProjectionAnnex {
    hardware: Option<HardwareData>,
    catalogue_parts: NodeParts,
    cluster_parts: NodeParts,
    work_memory_budgets: Option<WorkMemoryBudgets>,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct AuthoredHorizonDefinition {
    definition: HorizonDefinition,
    // The owner signal carries both deployment requests and greetings in the
    // same archive root. Keep the variable proposal facts out of that root.
    #[rkyv(with = rkyv::with::AsBox)]
    annex: ProjectionAnnex,
}

impl From<HorizonDefinition> for AuthoredHorizonDefinition {
    fn from(definition: HorizonDefinition) -> Self {
        Self {
            definition,
            annex: ProjectionAnnex::default(),
        }
    }
}

impl From<AuthoredHorizonDefinition> for HorizonDefinition {
    fn from(value: AuthoredHorizonDefinition) -> Self {
        value.definition
    }
}

pub trait AuthoredHorizonComposing {
    fn compose(
        self,
        cluster: AuthoredClusterDefinition,
    ) -> Result<AuthoredHorizonDefinition, Error>;
}

impl AuthoredHorizonComposing for AuthoredHorizonConfiguration {
    fn compose(
        self,
        cluster: AuthoredClusterDefinition,
    ) -> Result<AuthoredHorizonDefinition, Error> {
        let base = self
            .configuration
            .clone()
            .compose(cluster.cluster.clone())?;
        if let Some(budgets) = &cluster.work_memory_budgets {
            budgets.validate(&base.resolve()?)?;
        }
        Ok(AuthoredHorizonDefinition {
            definition: HorizonDefinition {
                horizon_configuration: self.configuration,
                cluster_definition: cluster.cluster,
            },
            annex: ProjectionAnnex {
                hardware: self.hardware,
                catalogue_parts: self.added_parts,
                cluster_parts: cluster.added_parts,
                work_memory_budgets: cluster.work_memory_budgets,
            },
        })
    }
}

pub trait AuthoredHorizonProjecting {
    fn has_hardware_data(&self) -> bool;
    fn has_projection_data(&self) -> bool;
    fn project(&self, node: &str) -> Result<Horizon, Error>;
}

impl AuthoredHorizonProjecting for AuthoredHorizonDefinition {
    fn has_hardware_data(&self) -> bool {
        self.annex.hardware.is_some()
            || !self.annex.catalogue_parts.is_empty()
            || !self.annex.cluster_parts.is_empty()
    }

    fn has_projection_data(&self) -> bool {
        self.has_hardware_data() || self.annex.work_memory_budgets.is_some()
    }

    fn project(&self, node: &str) -> Result<Horizon, Error> {
        let mut view = self.definition.project(node)?;
        if self.has_hardware_data() {
            view.node.video_decoders = Some(self.video_decoders(&view.node));
            for peer in view.ex_nodes.values_mut() {
                peer.video_decoders = Some(self.video_decoders(peer));
            }
        }
        if let Some(budgets) = &self.annex.work_memory_budgets {
            budgets.validate(&self.definition.resolve()?)?;
            for row in &budgets.0 {
                if row.node_name.0 == view.node.name {
                    view.node.work_memory_budget = Some(row.into());
                } else if let Some(peer) = view.ex_nodes.get_mut(&row.node_name.0) {
                    peer.work_memory_budget = Some(row.into());
                }
            }
        }
        Ok(view)
    }
}

trait HardwareProjecting {
    fn video_decoders(&self, node: &Node) -> VideoDecoders;
}

impl HardwareProjecting for AuthoredHorizonDefinition {
    fn video_decoders(&self, node: &Node) -> VideoDecoders {
        let mut video = VideoDecoders::default();
        let Some(hardware) = &self.annex.hardware else {
            return video;
        };
        let model_parts = hardware
            .computer_model_vector
            .iter()
            .filter(|model| node.machine.hardware.model.as_ref() == Some(&model.model_name.0))
            .flat_map(|model| &model.part_name_vector);
        let added = if self
            .definition
            .cluster_definition
            .cluster_nodes
            .0
            .iter()
            .any(|local| local.node_name.0 == node.name)
        {
            &self.annex.cluster_parts
        } else {
            &self.annex.catalogue_parts
        };
        let parts = model_parts
            .chain(added.get(&node.name).into_iter().flat_map(|p| &p.0))
            .collect::<std::collections::BTreeSet<_>>();
        for row in &hardware.hardware_row_vector {
            if let HardwareIdentity::PartName(name) = &row.hardware_identity
                && parts.contains(name)
            {
                for cap in &row.hardware_capability_vector {
                    match cap {
                        HardwareCapability::LeAudio => {}
                        HardwareCapability::DecodesAv1 => video.av1 = true,
                        HardwareCapability::DecodesH264 => video.h264 = true,
                        HardwareCapability::DecodesHevc => video.hevc = true,
                        HardwareCapability::DecodesMjpeg => video.mjpeg = true,
                        HardwareCapability::DecodesMpeg2 => video.mpeg2video = true,
                        HardwareCapability::DecodesVc1 => video.vc1 = true,
                        HardwareCapability::DecodesVp8 => video.vp8 = true,
                        HardwareCapability::DecodesVp9 => video.vp9 = true,
                    }
                }
            }
        }
        video
    }
}
