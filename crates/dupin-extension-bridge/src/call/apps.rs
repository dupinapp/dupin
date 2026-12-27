use dupin_host_services::apps::Target;
use dupin_host_services::effects::{Effect, Handler};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Nothing, Op, bounded};
use crate::services::Failure;

const MAX_APP_PATH_BYTES: usize = 4096;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AppArgs {
    pid: Option<u32>,
    path: Option<String>,
}

impl AppArgs {
    fn target(self) -> Result<Target, Failure> {
        match (self.pid, self.path) {
            (Some(pid), None) => Ok(Target::Pid(pid)),
            (None, Some(path)) => {
                bounded(&path, "path", MAX_APP_PATH_BYTES)?;
                if !path.starts_with('/') {
                    return Err(Failure::invalid("`path` must be absolute"));
                }
                Ok(Target::Path(path))
            }
            _ => Err(Failure::invalid(
                "name the app by exactly one of `pid` and `path`",
            )),
        }
    }
}

pub(super) struct Running;

impl Effect for Running {
    type Output = Result<Value, Failure>;
}

pub(super) enum Control {
    Hide(Target),
    Quit { target: Target, force: bool },
}

impl Effect for Control {
    type Output = Result<Value, Failure>;
}

pub(super) fn call(host: &(impl Handler<Running> + Handler<Control>), op: &Op<'_>) -> Result<Value, Failure> {
    match op.method {
        "running" => {
            let Nothing {} = op.decode()?;
            Ok(json!({ "apps": host.handle(Running)? }))
        }
        method @ ("hide" | "quit" | "forceQuit") => {
            let target = op.decode::<AppArgs>()?.target()?;
            let action = match method {
                "hide" => Control::Hide(target),
                _ => Control::Quit {
                    target,
                    force: method == "forceQuit",
                },
            };
            Ok(json!({ "outcome": host.handle(action)? }))
        }
        _ => Err(op.unknown()),
    }
}
