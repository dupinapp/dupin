use std::path::Path;

use dupin_broker::{FilesAccess, Scope};
use dupin_ext_sdk::{Types, api_version, check_types};
use dupin_js_runtime::Diagnostic;
use serde_json::{Map, Value, json};

use crate::extensions::Report;

pub(super) fn run(folder: &Path) -> Result<Report, Diagnostic> {
    let unavailable = |error: Diagnostic| {
        let area = match error.field.as_deref().unwrap_or_default().split('.').nth(1) {
            Some("preferences") => "preferences",
            Some("capabilities") => "capabilities",
            _ => "package",
        };
        Diagnostic::new(
            error.code.clone(),
            format!("Check {area} with `dupin ext check DIR`."),
        )
    };
    let checked = crate::extensions::check_package(folder).map_err(unavailable)?;
    let mut text = format!("Package and manifest valid. SDK API {}.\n", api_version());
    let mut permissions = Vec::new();
    let mut declarations = "not-applicable";
    let mut passed = true;
    if let Some(extension) = checked.extension {
        let file = folder.join(dupin_ext_sdk::DECLARATIONS_FILE);
        if let Ok(metadata) = file.symlink_metadata()
            && (!metadata.is_file() || metadata.len() > 4 * 1024 * 1024)
        {
            return Err(Diagnostic::new(
                "invalid-declarations",
                "Use a regular dupin.d.ts file of at most 4 MiB.",
            ));
        }
        let types = check_types(folder).map_err(unavailable)?;
        declarations = match types {
            Types::Current => "current",
            Types::Missing => "missing",
            Types::Different(None) => "unversioned",
            Types::Different(Some(version)) if version == api_version() => "edited",
            Types::Different(_) if types.is_outdated() => "outdated",
            Types::Different(_) => "newer",
        };
        text.push_str(&format!("dupin.d.ts {}.\n", super::describe_types(types)));
        if matches!(types, Types::Different(_)) {
            passed = false;
            text.push_str(if types.is_outdated() {
                "Run `dupin ext types DIR` to refresh declarations.\n"
            } else {
                "Use a newer Dupin to match these declarations.\n"
            });
        }
        for scope in extension.capabilities.scopes() {
            let key = scope.key().to_string();
            let os = scope.os_permission().map(|permission| permission.name());
            let (words, fields) = breadth(scope);
            text.push_str(&format!("Requests {key}"));
            if !words.is_empty() {
                text.push_str(&format!(" [{}]", words.join(", ")));
            }
            if let Some(name) = os {
                text.push_str(&format!(" (macOS {name})"));
            }
            if scope.needs_pick() {
                text.push_str(" (requires a selection)");
            }
            text.push('\n');
            let mut permission = fields;
            permission.insert("scope".into(), key.into());
            permission.insert("macOS".into(), os.into());
            permission.insert("needsSelection".into(), scope.needs_pick().into());
            permissions.push(Value::Object(permission));
        }
    }
    if permissions.is_empty() {
        text.push_str("No permissions requested.\n");
    }
    let report = json!({
        "passed": passed, "apiVersion": api_version(), "declarations": declarations,
        "permissions": permissions, "shaderPack": checked.shaders.shader_pack,
    });
    Ok(Report {
        passed,
        json: report,
        text,
    })
}

fn breadth(scope: &Scope) -> (Vec<String>, Map<String, Value>) {
    let mut words = Vec::new();
    let mut fields = Map::new();
    let mut flag = |key: &str, word: &str, on: bool| {
        fields.insert(key.into(), on.into());
        if on {
            words.push(word.to_owned());
        }
    };
    match scope {
        Scope::Http { methods, .. } => {
            words.extend(methods.iter().map(|method| method.as_str().to_owned()));
            fields.insert("methods".into(), json!(methods));
        }
        Scope::Files { access, .. } => {
            words.extend(access.iter().map(|access| match access {
                FilesAccess::Read => "read".to_owned(),
                FilesAccess::List => "list".to_owned(),
            }));
            fields.insert("access".into(), json!(access));
        }
        Scope::Exec {
            output,
            background,
            ssh_agent,
            ..
        } => {
            flag("output", "output", *output);
            flag("background", "background", *background);
            flag("sshAgent", "SSH agent", *ssh_agent);
        }
        Scope::Script { output, .. } => flag("output", "output", *output),
        Scope::Rows {
            fields: row_fields, ..
        } => {
            words.extend(row_fields.iter().map(|field| field.as_str().to_owned()));
            fields.insert("fields".into(), json!(row_fields));
        }
        Scope::Calendar {
            past_days,
            future_days,
        } => {
            words.push(format!("past days {past_days}"));
            words.push(format!("future days {future_days}"));
            fields.insert("pastDays".into(), (*past_days).into());
            fields.insert("futureDays".into(), (*future_days).into());
        }
        Scope::Reminders { completed_days } => {
            words.push(format!("completed days {completed_days}"));
            fields.insert("completedDays".into(), (*completed_days).into());
        }
        _ => {}
    }
    (words, fields)
}
