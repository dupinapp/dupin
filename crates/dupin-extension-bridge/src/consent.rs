use dupin_broker::{Broker, ClipboardAccess, PackageId, Scope, ScopeKey};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Review {
    pub subject: &'static str,
    pub summary: &'static str,
    pub warning: String,
}

impl Review {
    pub(super) fn for_scope(broker: &Broker, id: &PackageId, scope: &Scope) -> Option<Self> {
        let declared = broker.capabilities(id)?;
        if !declared.requires_review(scope) {
            return None;
        }
        let (subject, summary, detail, background) = match scope {
            Scope::Exec {
                background,
                ssh_agent,
                ..
            } => {
                let (subject, summary) = if *background {
                    (
                        "background execution",
                        "This program can run in the background with your full user access.",
                    )
                } else {
                    (
                        "command execution",
                        "This program runs with your full user access when you choose an action.",
                    )
                };
                let mut detail = String::from("It can use its own credentials, configuration and hooks.");
                if *ssh_agent {
                    detail.push_str(" It can also use every key in your SSH agent.");
                }
                (subject, summary, detail, *background)
            }
            Scope::Script { .. } => (
                "script execution",
                "This script runs with your full user access when you choose an action.",
                "It inherits Dupin's environment.".into(),
                false,
            ),
            _ => {
                let mut reads = Vec::new();
                let mut sites = Vec::new();
                let mut background = false;
                for other in declared.scopes() {
                    if let Scope::Http { origin, methods } = other {
                        if !matches!(scope, Scope::Http { .. }) || scope == other {
                            sites.push(origin.to_string());
                            background |= methods.iter().any(|m| !m.mutates());
                        }
                    } else if (matches!(scope, Scope::Http { .. }) || scope == other)
                        && let Some(data) = other.local_data()
                    {
                        reads.push(data);
                    }
                }
                reads.dedup();
                let summary = if background {
                    "This extension could send local data in the background."
                } else {
                    "This extension could send local data when you choose an action."
                };
                (
                    "data sharing",
                    summary,
                    format!(
                        "Allowing both would let it send data from {} to {}.",
                        reads.join(", "),
                        sites.join(", ")
                    ),
                    background,
                )
            }
        };
        let mut warning = format!("{summary} {detail}");
        if background {
            warning.push_str(" This can happen as you type, without choosing an action.");
            if declared
                .get(&ScopeKey::Clipboard(ClipboardAccess::Watch))
                .is_some()
            {
                warning.push_str(" If you allow clipboard watching, it can also happen when you copy something with the panel closed.");
            }
        }
        Some(Self {
            subject,
            summary,
            warning,
        })
    }
}
