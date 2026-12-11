//! Decoding one authored Datom document into the typed value it names.

use datom_codec::{Actualizing, Budget, Composing as DatomComposing, Potential};
use protos::ReaderBudget;

use super::error::Error;
use crate::*;

/// A document kind Horizon accepts in authored Datom text, together with the
/// decoding budget that kind is allowed to spend.
pub trait DatomDecoding: DatomComposing + Sized {
    /// The largest decode this document kind may cost.
    const BUDGET: i64;

    /// Decodes one authored document of this kind.
    fn decode(text: &str) -> Result<Self, Error> {
        let reader_budget = ReaderBudget::try_from(
            usize::try_from(Self::BUDGET).expect("positive decode budget fits usize"),
        )
        .expect("decode budget is a reader budget");
        Potential::<Self>::from(text)
            .actualize(&mut Budget {
                remaining: Self::BUDGET,
                reader: reader_budget,
                depth: 0,
                maximum_depth: 256,
            })
            .map_err(Error::Datom)
    }
}

/// The materialized, single-file Horizon proposal.
impl DatomDecoding for HorizonDefinition {
    const BUDGET: i64 = 16_384;
}

/// The externally authored generic-node catalogue.
impl DatomDecoding for HorizonConfiguration {
    const BUDGET: i64 = 16_384;
}

/// The cluster-owned membership and cluster facts.
impl DatomDecoding for ClusterDefinition {
    const BUDGET: i64 = 16_384;
}

/// The model catalogue and hardware rules that accompany this proposal.
impl DatomDecoding for HardwareLibrary {
    const BUDGET: i64 = <HorizonConfiguration as DatomDecoding>::BUDGET;
}

/// The sole typed command accepted by `horizon-compose`.
impl DatomDecoding for CompositionCommand {
    const BUDGET: i64 = 1_024;
}
