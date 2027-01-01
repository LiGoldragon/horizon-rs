//! The membership's work limits, resolved against the accounts on each node.
use std::collections::BTreeSet;

use crate::{Error, ResolvedCluster, WorkMemoryBudget, WorkMemoryBudgetView, WorkMemoryBudgets};

pub(super) trait ValidatingBudgets {
    fn validate(&self, cluster: &ResolvedCluster) -> Result<(), Error>;
}

impl ValidatingBudgets for WorkMemoryBudgets {
    fn validate(&self, cluster: &ResolvedCluster) -> Result<(), Error> {
        let mut nodes = BTreeSet::new();
        for row in &self.0 {
            let name = &row.node_name.0;
            let users = cluster
                .users_by_node
                .get(name)
                .ok_or_else(|| Error::UnknownNode(name.clone()))?;
            let shared = row.shared.0.0;
            let job = row.job.0.0;
            let mut accounts = BTreeSet::new();
            if !nodes.insert(name)
                || !(1..shared).contains(&job)
                || shared >= 100
                || row
                    .marked_job_max_option
                    .is_some_and(|limit| !(job..=shared).contains(&limit.0.0))
                || row
                    .recovery_option
                    .is_some_and(|limit| !(1..100).contains(&limit.0.0))
                || row.swap_max_option.is_some_and(|max| max.0 < 0)
                || row.ssh_account_vector.iter().any(|account| {
                    !accounts.insert(&account.user_name.0)
                        || !users.iter().any(|user| user.name == account.user_name.0)
                })
            {
                return Err(Error::InvalidWorkMemoryBudget { node: name.clone() });
            }
        }
        Ok(())
    }
}

impl From<&WorkMemoryBudget> for WorkMemoryBudgetView {
    fn from(row: &WorkMemoryBudget) -> Self {
        Self {
            shared_percent: row.shared.0.0,
            job_percent: row.job.0.0,
            marked_job_max_percent: row.marked_job_max_option.map(|v| v.0.0),
            recovery_percent: row.recovery_option.map(|v| v.0.0),
            swap_max: row.swap_max_option.map(|v| v.0),
            ssh_accounts: row
                .ssh_account_vector
                .iter()
                .map(|account| {
                    (
                        account.user_name.0.clone(),
                        account
                            .login_shell_option
                            .as_ref()
                            .map(|shell| shell.0.clone()),
                    )
                })
                .collect(),
            outside_commands: row
                .outside_commands_option
                .as_ref()
                .map(|commands| commands.0.iter().map(|command| command.0.clone()).collect()),
        }
    }
}
