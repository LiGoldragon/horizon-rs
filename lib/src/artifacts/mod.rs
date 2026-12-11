//! Offline conversion of standalone Horizon definitions with authenticated
//! writer and encoding evidence. The ordinary readers never use this module.

mod canonicalizing;

#[path = "frozen/writer_019.rs"]
mod writer_019;
#[path = "frozen/writer_020.rs"]
mod writer_020;

use canonicalizing::WithHardwareLibrary;

#[cfg(feature = "datom")]
use crate::DatomDecoding;
use crate::{HardwareLibrary, HorizonDefinition};

/// The exact Horizon source revision of an artifact's writer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WriterRevision<'revision>(pub &'revision str);

/// The encoding asserted by the writer's receipt, not inferred from bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtifactEncoding {
    Datom,
    Rkyv,
}

/// One authenticated claim about the complete bytes of an artifact.
///
/// The caller authenticates the receipt and binds it to `attested_bytes`
/// (for example, by verifying its digest). Neither an untrusted file label
/// nor a successful decode establishes provenance.
pub struct ArtifactProvenance<'artifact> {
    pub writer: WriterRevision<'artifact>,
    pub encoding: ArtifactEncoding,
    pub attested_bytes: &'artifact [u8],
}

/// A standalone artifact and the independently authenticated claims about it.
pub struct HorizonArtifact<'artifact> {
    pub bytes: &'artifact [u8],
    pub provenance: &'artifact [ArtifactProvenance<'artifact>],
}

#[derive(Debug, thiserror::Error)]
pub enum ConversionError {
    #[error("no authenticated Horizon writer provenance")]
    MissingProvenance,
    #[error("authenticated claims disagree on the bytes, writer, or encoding")]
    ContradictoryProvenance,
    #[error("the staged Horizon 0.25 archive is not a predecessor of this format")]
    UnadoptedHardwarePreview025,
    #[error("the staged Horizon 0.26 archive is not a predecessor of this format")]
    UnadoptedHardwarePreview026,
    #[error("no frozen Horizon reader for the authenticated writer")]
    UnknownWriter,
    #[error("Datom conversion requires the datom feature")]
    #[cfg(not(feature = "datom"))]
    DatomUnavailable,
    #[error("invalid UTF-8 in Horizon Datom")]
    #[cfg(feature = "datom")]
    InvalidText(#[from] std::str::Utf8Error),
    #[error("invalid Horizon Datom for the authenticated writer")]
    #[cfg(feature = "datom")]
    InvalidDatom(#[from] crate::projection::Error),
    #[error("invalid Horizon archive for the authenticated writer")]
    InvalidArchive(#[from] rkyv::rancor::Error),
}

pub trait ConvertingHorizonArtifact {
    /// Select one frozen reader before parsing any bytes and convert its
    /// typed value to the canonical definition. Never mutates the artifact.
    fn convert(
        &self,
        hardware_library: HardwareLibrary,
    ) -> Result<HorizonDefinition, ConversionError>;
}

impl ConvertingHorizonArtifact for HorizonArtifact<'_> {
    fn convert(
        &self,
        hardware_library: HardwareLibrary,
    ) -> Result<HorizonDefinition, ConversionError> {
        let first = self
            .provenance
            .first()
            .ok_or(ConversionError::MissingProvenance)?;
        if self.provenance.iter().any(|claim| {
            claim.writer != first.writer
                || claim.encoding != first.encoding
                || claim.attested_bytes != self.bytes
        }) {
            return Err(ConversionError::ContradictoryProvenance);
        }

        match FrozenWriter::try_from(first.writer)? {
            FrozenWriter::Running019 => {
                writer_019::HorizonDefinition::read(first.encoding, self.bytes)
                    .map(|definition| definition.with_library(hardware_library))
            }
            FrozenWriter::Public020 => {
                writer_020::HorizonDefinition::read(first.encoding, self.bytes)
                    .map(|definition| definition.with_library(hardware_library))
            }
        }
    }
}

enum FrozenWriter {
    Running019,
    Public020,
}

impl TryFrom<WriterRevision<'_>> for FrozenWriter {
    type Error = ConversionError;

    fn try_from(revision: WriterRevision<'_>) -> Result<Self, Self::Error> {
        const RUNNING: &str = include_str!("../../ethos/legacy/writer_019.revision");
        const PUBLIC: &str = include_str!("../../ethos/legacy/writer_020.revision");
        const PREVIEW_025: &str = include_str!("../../ethos/legacy/writer_025.revision");
        const PREVIEW_026: &str = include_str!("../../ethos/legacy/writer_026.revision");
        match revision.0 {
            PREVIEW_025 => Err(ConversionError::UnadoptedHardwarePreview025),
            PREVIEW_026 => Err(ConversionError::UnadoptedHardwarePreview026),
            RUNNING => Ok(Self::Running019),
            PUBLIC => Ok(Self::Public020),
            _ => Err(ConversionError::UnknownWriter),
        }
    }
}

trait ReadingArtifact: Sized {
    fn read(encoding: ArtifactEncoding, bytes: &[u8]) -> Result<Self, ConversionError>;
}

macro_rules! horizon_artifact_readers {
    ($($writer:ident),+ $(,)?) => {$(
        #[cfg(feature = "datom")]
        impl DatomDecoding for $writer::HorizonDefinition {
            const BUDGET: i64 = <HorizonDefinition as DatomDecoding>::BUDGET;
        }

        impl ReadingArtifact for $writer::HorizonDefinition {
            fn read(encoding: ArtifactEncoding, bytes: &[u8]) -> Result<Self, ConversionError> {
                match encoding {
                    #[cfg(feature = "datom")]
                    ArtifactEncoding::Datom => Ok(Self::decode(std::str::from_utf8(bytes)?)?),
                    #[cfg(not(feature = "datom"))]
                    ArtifactEncoding::Datom => Err(ConversionError::DatomUnavailable),
                    ArtifactEncoding::Rkyv => Ok(rkyv::from_bytes::<Self, rkyv::rancor::Error>(bytes)?),
                }
            }
        }
    )+};
}

horizon_artifact_readers!(writer_019, writer_020);
