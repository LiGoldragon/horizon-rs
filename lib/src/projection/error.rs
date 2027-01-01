//! Every way resolution or projection of a Horizon definition can refuse.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("node {node:?} has duplicate or invalid work memory limits or SSH accounts")]
    InvalidWorkMemoryBudget { node: String },
    #[error("user {user:?} declares UsageBeat on node {node:?} without AgentStack there")]
    UsageBeatWithoutAgentStack { user: String, node: String },
    #[error("user {user:?} declares UsageBeat on both {first:?} and {second:?}")]
    UsageBeatMultipleNodes {
        user: String,
        first: String,
        second: String,
    },
    #[error("user {user:?} synchronization has identical master and replica node {node:?}")]
    SynchronizationSameNode { user: String, node: String },
    #[error("user {user:?} synchronization names unknown node {node:?}")]
    SynchronizationUnknownNode { user: String, node: String },
    #[error(
        "user {user:?} synchronization has no declared account or required master identity on node {node:?}"
    )]
    SynchronizationUserAbsent { user: String, node: String },
    #[error(
        "user {user:?} synchronization master key from {master:?} is not authorized by the account on replica {replica:?}"
    )]
    SynchronizationMasterKeyUnauthorized {
        user: String,
        master: String,
        replica: String,
    },
    #[error("user {user:?} synchronization has invalid home-relative tree {tree:?}")]
    SynchronizationInvalidTree { user: String, tree: String },
    #[error(
        "user {user:?} synchronizations on node {node:?} overlap trees {first:?} and {second:?}"
    )]
    SynchronizationOverlappingTrees {
        user: String,
        node: String,
        first: String,
        second: String,
    },
    #[error("node {node:?} requires one battery policy with 0 <= action < critical < low <= 100")]
    InvalidBatteryPowerPolicy { node: String },
    #[error("node {node:?} may declare one Headroom with 0 < Low < High (GiB)")]
    InvalidHeadroom { node: String },
    #[error(
        "node {node:?} may declare one MemoryCeiling with each share in 1..=99 and their sum below 100"
    )]
    InvalidMemoryCeiling { node: String },
    #[error(
        "node {node:?} may declare one BatteryCare with 0 < Resume < Limit <= 100 and FullEvery >= 1"
    )]
    InvalidBatteryCare { node: String },
    #[error("node {node:?} may declare at most one MediaCenter")]
    DuplicateMediaCenter { node: String },
    #[error("node {node:?} declares MediaCenter without MediaCenterConfiguration and HomeRoot")]
    UnconfiguredMediaCenter { node: String },
    #[error("MediaDirectory must name a directory within the media center user's Home: {0:?}")]
    InvalidMediaDirectory(String),
    #[error("media center user {0:?} is already a cluster user")]
    MediaCenterUserCollision(String),
    #[error("HomeRoot must be an absolute path without parent traversal: {0:?}")]
    InvalidHomeRoot(String),
    #[error("user name is not one component of a Home path: {0:?}")]
    InvalidUserHome(String),
    #[error("user {0:?} declares local mounts without a cluster HomeRoot")]
    MissingLocalMountHomeRoot(String),
    #[error("user {user:?} has an invalid home-relative local mount path {path:?}")]
    InvalidLocalMountPath { user: String, path: String },
    #[error("user {user:?} local mount paths overlap: {source_path:?} and {destination:?}")]
    LocalMountOverlap {
        user: String,
        source_path: std::path::PathBuf,
        destination: std::path::PathBuf,
    },
    #[error("user {user:?} has duplicate local mount destination {destination:?}")]
    DuplicateLocalMountDestination {
        user: String,
        destination: std::path::PathBuf,
    },
    #[error(
        "user {user:?} local mount destination {destination:?} is inside synchronized tree {tree:?}"
    )]
    SynchronizedLocalMountDestination {
        user: String,
        destination: std::path::PathBuf,
        tree: String,
    },
    #[cfg(feature = "datom")]
    #[error("datom: {0:?}")]
    Datom(datom_codec::Error),
    #[error("generic catalogue contains duplicate node {0:?}")]
    DuplicateGenericNode(String),
    #[error("cluster contains duplicate local node {0:?}")]
    DuplicateClusterNode(String),
    #[error("cluster selects generic node {0:?} more than once")]
    DuplicateGenericSelection(String),
    #[error("cluster selects unknown generic node {0:?}")]
    UnknownGenericNode(String),
    #[error("selected generic node {0:?} conflicts with a cluster-local node")]
    NodeCollision(String),
    #[error("resolved cluster has no node {0:?}")]
    UnknownNode(String),
    #[error("metal node {0:?} has no architecture")]
    MissingMetalArchitecture(String),
    #[error("external VM {0:?} has no architecture")]
    MissingExternalVmArchitecture(String),
    #[error("VM {node:?} names unknown cluster host {host:?}")]
    UnknownVmHost { node: String, host: String },
    #[error("VM {node:?} names hosts with different architectures")]
    VmHostArchitecture { node: String },
    #[error("VM host graph cycles at {0:?}")]
    VmHostCycle(String),
    #[error("trusted cluster has more than one TailnetController: {first:?}, {second:?}")]
    MultipleTailnetControllers { first: String, second: String },
    #[error("node {node:?} has an invalid RouterUsbParentPowerOn capability")]
    InvalidRouterUsbParentPowerOn { node: String },
    #[error("node {node:?} has an invalid PreferredWiredInternet capability")]
    InvalidPreferredWiredInternet { node: String },
}
