use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use dupin_broker::{Permit, Request, Scope, ScopeKey};
use dupin_host_services::effects::Handler;
use dupin_host_services::exec;

use super::Host;
use crate::Failure;
use crate::call::authority::revoked;
use crate::call::exec::{MAX_INPUT_BYTES, Run, Target, placeholder};

const EXEC_MARGIN: Duration = Duration::from_millis(250);

impl Handler<Run> for Host<'_> {
    fn handle(&self, run: Run) -> Result<exec::Outcome, Failure> {
        let request = match run.target {
            Target::Script(name) => {
                let output = self.declares_output(&ScopeKey::Script(name.clone()));
                Request::Script { name, output }
            }
            Target::Profile(profile) => Request::Exec { profile },
        };
        let permit = self.session.permit(&request, self.asker)?;
        let timeout = self
            .deadline
            .saturating_duration_since(Instant::now())
            .saturating_sub(EXEC_MARGIN)
            .min(exec::DEFAULT_TIMEOUT);
        if timeout.is_zero() {
            return Err(Failure::new(
                "timeout",
                "the call has no time left to run a command",
            ));
        }
        let profile = profile(&request, &permit, timeout)?;
        self.session.effect(&permit, self.asker, |authority| {
            self.session
                .bridge
                .services
                .exec
                .run(&profile, &run.inputs, self.asker.ended, authority)
                .map_err(|error| match error {
                    exec::ExecError::Revoked => revoked(),
                    exec::ExecError::InvalidInput { .. }
                    | exec::ExecError::UnknownInput(_)
                    | exec::ExecError::InvalidProfile(_) => Failure::invalid(error.to_string()),
                    exec::ExecError::Unavailable(_) => Failure::new("unavailable", error.to_string()),
                    exec::ExecError::Failed(_) => Failure::new("failed", error.to_string()),
                })
        })
    }
}

impl Host<'_> {
    fn declares_output(&self, key: &ScopeKey) -> bool {
        self.session
            .bridge
            .lock()
            .broker
            .consents(&self.session.package)
            .iter()
            .any(|(scope, _)| scope.key() == *key && matches!(scope, Scope::Script { output: true, .. }))
    }
}

fn profile(request: &Request, permit: &Permit, timeout: Duration) -> Result<exec::Profile, Failure> {
    let unavailable = |error: exec::ExecError| Failure::new("unavailable", error.to_string());
    match (request, permit.scope()) {
        (Request::Script { name: expected, .. }, Scope::Script { name, output }) if name == expected => {
            exec::Profile::new(
                name.as_str(),
                exec::Target::Script(name.to_string()),
                &[],
                BTreeMap::new(),
                exec::Options {
                    return_output: *output,
                    timeout,
                    ..exec::Options::default()
                },
            )
            .map_err(unavailable)
        }
        (Request::Exec { profile }, scope @ Scope::Exec { name, .. }) if name == profile => {
            let binding = permit
                .binding()
                .ok_or_else(|| Failure::new("failed", "no program was picked for the profile"))?;
            timed_profile(scope, binding, timeout).map_err(unavailable)
        }
        _ => Err(Failure::new("failed", "the permit doesn't name a program")),
    }
}

fn timed_profile(
    scope: &Scope,
    program: &std::path::Path,
    timeout: Duration,
) -> Result<exec::Profile, exec::ExecError> {
    let Scope::Exec {
        name,
        args,
        output,
        ssh_agent,
        output_bytes,
        ..
    } = scope
    else {
        return Err(exec::ExecError::InvalidProfile(
            "the scope doesn't run a program".into(),
        ));
    };
    let inputs = args
        .iter()
        .filter_map(|arg| placeholder(arg))
        .map(|name| {
            (
                name,
                exec::Input {
                    kind: exec::InputKind::Text {
                        max_bytes: MAX_INPUT_BYTES,
                        multiline: false,
                        option_like: false,
                    },
                    required: true,
                },
            )
        })
        .collect();
    let template: Vec<&str> = args.iter().map(String::as_str).collect();
    exec::Profile::new(
        name.as_str(),
        exec::Target::Executable(program.to_path_buf()),
        &template,
        inputs,
        exec::Options {
            return_output: *output,
            ssh_agent: *ssh_agent,
            timeout,
            output_bytes: output_bytes.map_or(exec::DEFAULT_OUTPUT_BYTES, |bytes| bytes as usize),
            ..exec::Options::default()
        },
    )
}
