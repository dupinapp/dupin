use std::collections::BTreeMap;

use dupin_broker::ScopeName;
use dupin_host_services::effects::{Effect, Handler};
use dupin_host_services::exec;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Op, bounded, scope_name};
use crate::services::Failure;

const MAX_INPUTS: usize = 32;
pub(super) const MAX_INPUT_BYTES: usize = 4 * 1024;
const SCRIPT_PREFIX: &str = "@script:";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExecArgs {
    profile: String,
    #[serde(default)]
    inputs: BTreeMap<String, Value>,
}

pub(super) enum Target {
    Profile(ScopeName),
    Script(ScopeName),
}

pub(super) struct Run {
    pub(super) target: Target,
    pub(super) inputs: BTreeMap<String, exec::Value>,
}

impl Effect for Run {
    type Output = Result<exec::Outcome, Failure>;
}

pub(super) fn call(host: &impl Handler<Run>, op: &Op<'_>) -> Result<Value, Failure> {
    if op.method != "run" {
        return Err(op.unknown());
    }
    let args: ExecArgs = op.decode()?;
    let inputs = inputs(args.inputs)?;
    let target = match args.profile.strip_prefix(SCRIPT_PREFIX) {
        Some(name) => Target::Script(scope_name(name)?),
        None => Target::Profile(scope_name(&args.profile)?),
    };
    let outcome = host.handle(Run { target, inputs })?;
    let (code, signal, timed_out) = match outcome.exit {
        exec::Exit::Code(code) => (Some(code), false, false),
        exec::Exit::Signal => (None, true, false),
        exec::Exit::TimedOut => (None, false, true),
        exec::Exit::Cancelled => return Err(Failure::new("cancelled", "the command was cancelled")),
    };
    let mut result = json!({ "code": code, "signal": signal, "timedOut": timed_out });
    if let Some(output) = outcome.output {
        result["stdout"] = output.stdout.into();
        result["stderr"] = output.stderr.into();
        result["truncated"] = output.truncated.into();
    }
    Ok(result)
}

fn inputs(inputs: BTreeMap<String, Value>) -> Result<BTreeMap<String, exec::Value>, Failure> {
    if inputs.len() > MAX_INPUTS {
        return Err(Failure::invalid(format!("at most {MAX_INPUTS} inputs")));
    }
    let mut values = BTreeMap::new();
    for (name, value) in inputs {
        let value = match value {
            Value::String(text) => {
                bounded(&text, &name, MAX_INPUT_BYTES)?;
                exec::Value::Text(text)
            }
            Value::Number(number) => match number.as_i64() {
                Some(number) => exec::Value::Integer(number),
                None => return Err(Failure::invalid(format!("`{name}` must be a whole number"))),
            },
            _ => {
                return Err(Failure::invalid(format!(
                    "`{name}` must be text or a whole number"
                )));
            }
        };
        values.insert(name, value);
    }
    Ok(values)
}

pub(crate) fn placeholder(arg: &str) -> Option<String> {
    let unescaped = arg.replace("{{", "").replace("}}", "");
    let start = unescaped.find('{')?;
    let end = start + unescaped[start..].find('}')?;
    Some(unescaped[start + 1..end].to_owned())
}
