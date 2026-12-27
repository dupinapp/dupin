use dupin_broker::{Broker, Capabilities, ClipboardAccess, PackageId, Scope, ScopeKey};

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
            _ => return Some(Self::sharing(declared, scope)),
        };
        let mut warning = format!("{summary} {detail}");
        if background {
            warning.push_str(" This can happen as you type, without choosing an action.");
            if watches_clipboard(declared) {
                warning.push_str(" If you allow clipboard watching, it can also happen when you copy something with the panel closed.");
            }
        }
        if declared.shares_local_data(scope) {
            warning.push(' ');
            warning.push_str(&Self::sharing(declared, scope).warning);
        }
        Some(Self {
            subject,
            summary,
            warning,
        })
    }

    fn sharing(declared: &Capabilities, scope: &Scope) -> Self {
        let network = matches!(scope, Scope::Http { .. });
        let mut reads = Vec::new();
        let mut background = Vec::new();
        let mut on_action = Vec::new();
        for other in declared.scopes() {
            if let Scope::Http { origin, methods } = other {
                if network && scope != other {
                    continue;
                }
                for (mutating, destinations) in [(false, &mut background), (true, &mut on_action)] {
                    let allowed = methods
                        .iter()
                        .filter(|method| method.mutates() == mutating)
                        .map(|method| method.as_str())
                        .collect::<Vec<_>>();
                    if !allowed.is_empty() {
                        destinations.push(format!("{} to {origin}", allowed.join(" or ")));
                    }
                }
            } else if (network || scope == other)
                && let Some(data) = other.local_data()
                && !reads.contains(&data)
            {
                reads.push(data);
            }
        }

        let mut warning = if network {
            let mut text = String::from(
                "This extension could send text after its keyword, submitted form values and extension preferences.",
            );
            if !reads.is_empty() {
                text.push_str(&format!(
                    " With separate permission it could also send {}.",
                    reads.join(", ")
                ));
            }
            text
        } else {
            format!(
                "With network access, this extension could send {}.",
                reads.join(", ")
            )
        };
        if !background.is_empty() {
            warning.push_str(&format!(
                " It can send {} as you type or during a background refresh.",
                background.join(", ")
            ));
            if watches_clipboard(declared) {
                warning.push_str(" With clipboard watching allowed, it can also send these requests when you copy something with the panel closed.");
            }
        }
        if !on_action.is_empty() {
            warning.push_str(&format!(
                " It can send {} only when you choose an action.",
                on_action.join(", ")
            ));
        }
        Self {
            subject: "data sharing",
            summary: if background.is_empty() {
                "It could send data when you choose an action."
            } else {
                "It could send data as you type or in the background."
            },
            warning,
        }
    }
}

fn watches_clipboard(declared: &Capabilities) -> bool {
    declared
        .get(&ScopeKey::Clipboard(ClipboardAccess::Watch))
        .is_some()
}
