//! Decoding one authored Datom document into the typed value it names.

use datom_codec::{
    Actualizing, Branchable, Budget, Composing as DatomComposing, Compositional, Datom,
    Datomizable, Form, Potential,
};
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
        let reader_budget =
            usize::try_from(Self::BUDGET).expect("positive decode budget fits usize");
        Potential::<Authored<Self>>::from(text)
            .actualize(&mut Budget {
                remaining: Self::BUDGET,
                reader: ReaderBudget {
                    remaining: reader_budget,
                },
                depth: 0,
                maximum_depth: 256,
            })
            .map(|authored| authored.0)
            .map_err(Error::Datom)
    }

    /// Compose the authored shape after supplying absent additive fields.
    #[doc(hidden)]
    fn compose_authored(datom: &Datom, budget: &mut Budget) -> Result<Self, datom_codec::Error> {
        Self::compose(datom, budget)
    }
}

struct Authored<T>(T);

impl<T: DatomDecoding> DatomComposing for Authored<T> {
    fn compose(datom: &Datom, budget: &mut Budget) -> Result<Self, datom_codec::Error> {
        T::compose_authored(datom, budget).map(Self)
    }
}

/// Extend an older record by its single missing final position. Positions
/// already present, and all other forms, still go to the generated composer.
trait ParentShape {
    fn final_position<Record: Compositional>(&mut self, default: &impl Datomizable);
    fn complete_cluster(&mut self);
}

impl ParentShape for Datom {
    fn final_position<Record: Compositional>(&mut self, default: &impl Datomizable) {
        let position = Record::ARITY - 1;
        if let Form::Struct(fields) = &mut self.form
            && i64::try_from(fields.len()).ok() == Some(position)
        {
            fields.push(default.datomize(self.path.child(position)));
        }
    }

    fn complete_cluster(&mut self) {
        const CLUSTER_USERS: usize = 3;
        self.final_position::<ClusterDefinition>(&Option::<HomeRoot>::None);
        if let Form::Struct(fields) = &mut self.form
            && let Some(Datom {
                form: Form::Vector(users),
                ..
            }) = fields.get_mut(CLUSTER_USERS)
        {
            for user in users {
                user.final_position::<UserDefinition>(&LocalMounts::new());
            }
        }
    }
}

/// The materialized, single-file Horizon proposal.
impl DatomDecoding for HorizonDefinition {
    const BUDGET: i64 = 16_384;

    fn compose_authored(datom: &Datom, budget: &mut Budget) -> Result<Self, datom_codec::Error> {
        const HORIZON_CLUSTER: usize = 1;
        let mut authored = datom.clone();
        if let Form::Struct(fields) = &mut authored.form
            && let Some(cluster) = fields.get_mut(HORIZON_CLUSTER)
        {
            cluster.complete_cluster();
        }
        Self::compose(&authored, budget)
    }
}

/// The externally authored generic-node catalogue.
impl DatomDecoding for HorizonConfiguration {
    const BUDGET: i64 = 16_384;
}

/// The cluster-owned membership and cluster facts.
impl DatomDecoding for ClusterDefinition {
    const BUDGET: i64 = 16_384;

    fn compose_authored(datom: &Datom, budget: &mut Budget) -> Result<Self, datom_codec::Error> {
        let mut authored = datom.clone();
        authored.complete_cluster();
        Self::compose(&authored, budget)
    }
}

/// The sole typed command accepted by `horizon-compose`.
impl DatomDecoding for CompositionCommand {
    const BUDGET: i64 = 1_024;
}
