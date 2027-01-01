//! Extend only the declared positional tails. Strip those tails before
//! composing the unchanged records, and omit them when they have no value.

use datom_codec::{
    Branchable, Budget, Composable, Composing, Compositional, Datom, Datomizable, Error, Form,
    Integer, Positions,
};

use super::{AuthoredClusterDefinition, AuthoredHorizonConfiguration, AuthoredHorizonDefinition};
use crate::{
    ClusterDefinition, DatomDecoding, Hardware, HorizonConfiguration, HorizonDefinition, NodeName,
};

impl DatomDecoding for AuthoredHorizonConfiguration {
    const BUDGET: i64 = HorizonConfiguration::BUDGET;
}

impl DatomDecoding for AuthoredClusterDefinition {
    const BUDGET: i64 = ClusterDefinition::BUDGET;
}

impl DatomDecoding for AuthoredHorizonDefinition {
    const BUDGET: i64 = HorizonDefinition::BUDGET;
}

#[derive(datom_codec::Compositional)]
struct AuthoredHorizonText {
    configuration: AuthoredHorizonConfiguration,
    cluster: AuthoredClusterDefinition,
}

impl Composing for AuthoredHorizonDefinition {
    fn compose(datom: &Datom, budget: &mut Budget) -> Result<Self, Error> {
        datom.compose_positions(budget)
    }
}

impl Compositional for AuthoredHorizonDefinition {
    const ARITY: Integer = AuthoredHorizonText::ARITY;

    fn from_positions(positions: Positions<'_>) -> Result<Self, Error> {
        let text = AuthoredHorizonText::from_positions(positions)?;
        Ok(Self {
            definition: HorizonDefinition {
                horizon_configuration: text.configuration.configuration,
                cluster_definition: text.cluster.cluster,
            },
            annex: super::ProjectionAnnex {
                hardware: text.configuration.hardware,
                catalogue_parts: text.configuration.added_parts,
                cluster_parts: text.cluster.added_parts,
                work_memory_budgets: text.cluster.work_memory_budgets,
            },
        })
    }
}

impl Datomizable for AuthoredHorizonDefinition {
    fn datomize(&self, at: datom_codec::Path) -> Datom {
        let mut base = self.definition.datomize(at);
        if let Form::Struct(fields) = &mut base.form
            && let [configuration, cluster] = fields.as_mut_slice()
        {
            configuration.write_parts(Scope::Catalogue, &self.annex.catalogue_parts);
            configuration.write_tail(self.annex.hardware.as_ref());
            cluster.write_parts(Scope::Membership, &self.annex.cluster_parts);
            cluster.write_tail(self.annex.work_memory_budgets.as_ref());
        }
        base
    }
}

impl Composing for AuthoredHorizonConfiguration {
    fn compose(datom: &Datom, budget: &mut Budget) -> Result<Self, Error> {
        let mut base = datom.clone();
        let hardware = base.take_tail(HorizonConfiguration::ARITY, budget)?;
        let added_parts = base.take_parts(Scope::Catalogue, budget)?;
        Ok(Self {
            configuration: base.compose(budget)?,
            hardware,
            added_parts,
        })
    }
}

impl Datomizable for AuthoredHorizonConfiguration {
    fn datomize(&self, at: datom_codec::Path) -> Datom {
        let mut base = self.configuration.datomize(at);
        base.write_parts(Scope::Catalogue, &self.added_parts);
        base.write_tail(self.hardware.as_ref());
        base
    }
}

impl Composing for AuthoredClusterDefinition {
    fn compose(datom: &Datom, budget: &mut Budget) -> Result<Self, Error> {
        let mut base = datom.clone();
        let work_memory_budgets = base.take_tail(ClusterDefinition::ARITY, budget)?;
        let added_parts = base.take_parts(Scope::Membership, budget)?;
        Ok(Self {
            cluster: base.compose(budget)?,
            work_memory_budgets,
            added_parts,
        })
    }
}

impl Datomizable for AuthoredClusterDefinition {
    fn datomize(&self, at: datom_codec::Path) -> Datom {
        let mut base = self.cluster.datomize(at);
        base.write_parts(Scope::Membership, &self.added_parts);
        base.write_tail(self.work_memory_budgets.as_ref());
        base
    }
}

enum Scope {
    Catalogue,
    Membership,
}

trait HardwareTails {
    fn take_tail<T: Composing>(
        &mut self,
        prefix: Integer,
        budget: &mut Budget,
    ) -> Result<Option<T>, Error>;
    fn write_tail<T: Datomizable>(&mut self, value: Option<&T>);
    fn take_parts(&mut self, scope: Scope, budget: &mut Budget) -> Result<super::NodeParts, Error>;
    fn write_parts(&mut self, scope: Scope, parts: &super::NodeParts);
    fn nodes(&mut self, scope: Scope) -> &mut [Datom];
    fn hardware(&mut self) -> Option<&mut Datom>;
}

impl HardwareTails for Datom {
    fn take_tail<T: Composing>(
        &mut self,
        prefix: Integer,
        budget: &mut Budget,
    ) -> Result<Option<T>, Error> {
        match &mut self.form {
            Form::Struct(fields)
                if Integer::try_from(fields.len()).ok() == Some(prefix + 1)
                    && matches!(
                        fields.last().map(|field| &field.form),
                        Some(Form::Variant(head, _)) if head.0 == "Some"
                    ) =>
            {
                fields
                    .pop()
                    .expect("the optional tail is present")
                    .compose(budget)
            }
            _ => Ok(None),
        }
    }

    fn write_tail<T: Datomizable>(&mut self, value: Option<&T>) {
        if let (Some(value), Form::Struct(fields)) = (value, &mut self.form) {
            let next = Integer::try_from(fields.len()).expect("record arity fits an Integer");
            fields.push(Some(value).datomize(self.path.child(next)));
        }
    }

    fn take_parts(&mut self, scope: Scope, budget: &mut Budget) -> Result<super::NodeParts, Error> {
        let mut result = super::NodeParts::new();
        for node in self.nodes(scope) {
            if let Some(hardware) = node.hardware()
                && let Some(parts) = hardware.take_tail(Hardware::ARITY, budget)?
            {
                let Form::Struct(fields) = &node.form else {
                    continue;
                };
                let Some(field) = fields.first() else {
                    continue;
                };
                let name = field.compose::<NodeName>(budget)?.0;
                result.insert(name, parts);
            }
        }
        Ok(result)
    }

    fn write_parts(&mut self, scope: Scope, parts: &super::NodeParts) {
        for node in self.nodes(scope) {
            if let Form::Struct(fields) = &node.form
                && let Some(name) = fields.first()
                && let Form::Bare(name) | Form::String(name) = &name.form
                && let Some(added) = parts.get(name)
                && let Some(hardware) = node.hardware()
            {
                hardware.write_tail(Some(added));
            }
        }
    }

    fn nodes(&mut self, scope: Scope) -> &mut [Datom] {
        let index = match scope {
            Scope::Catalogue => 0,  // GenericNodes
            Scope::Membership => 1, // ClusterNodes, after ClusterName
        };
        if let Form::Struct(fields) = &mut self.form
            && let Some(Datom {
                form: Form::Vector(nodes),
                ..
            }) = fields.get_mut(index)
        {
            return nodes;
        }
        &mut []
    }

    fn hardware(&mut self) -> Option<&mut Datom> {
        let Form::Struct(node) = &mut self.form else {
            return None;
        };
        let Form::Variant(kind, machine) = &mut node.get_mut(4)?.form else {
            return None;
        };
        if !matches!(kind.0.as_str(), "Metal" | "VirtualMachine") {
            return None;
        }
        let Form::Struct(fields) = &mut machine.form else {
            return None;
        };
        // Architecture or VirtualMachineHost, then Hardware in both cases.
        fields.get_mut(1)
    }
}
