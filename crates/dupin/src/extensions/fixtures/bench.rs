use std::path::Path;
use std::time::{Duration, Instant};

use dupin_ext_sdk::fixture::{self, Action};
use dupin_js_runtime::Diagnostic;
use serde_json::{Value, json};

use super::replay::replay_with_host;
use super::{Report, load_as_launched};

#[cfg(target_os = "macos")]
fn peak_footprint(pid: u32) -> Option<u64> {
    let mut usage = std::mem::MaybeUninit::<libc::rusage_info_v4>::zeroed();
    let status =
        unsafe { libc::proc_pid_rusage(pid.cast_signed(), libc::RUSAGE_INFO_V4, usage.as_mut_ptr().cast()) };
    (status == 0).then(|| unsafe { usage.assume_init() }.ri_lifetime_max_phys_footprint)
}

#[cfg(not(target_os = "macos"))]
fn peak_footprint(_: u32) -> Option<u64> {
    None
}

fn summary(samples: &mut [Duration], label: &str, text: &mut String) -> Value {
    samples.sort_unstable();
    let median = samples[(samples.len() - 1) / 2].as_nanos();
    let p95 = samples[(95 * samples.len()).div_ceil(100) - 1].as_nanos();
    text.push_str(&format!("{label}: p50 {median} ns, p95 {p95} ns\n"));
    json!({"p50Ns": median, "p95Ns": p95})
}

pub fn bench(folder: &Path, iterations: usize) -> Result<Report, Diagnostic> {
    if !(1..=20).contains(&iterations) {
        return Err(Diagnostic::new("invalid-iterations", "Use 1 to 20 iterations."));
    }
    let deadline = Instant::now() + Duration::from_secs(60);
    let expired = || Instant::now() >= deadline;
    let timeout = || {
        Diagnostic::new(
            "bench-timeout",
            "Benchmark exceeded 60 seconds. Try fewer iterations.",
        )
    };
    let failed = |error: Diagnostic| {
        Diagnostic::new(error.code.clone(), "Check the package with `dupin ext test DIR`.")
    };
    let extension = load_as_launched(folder).map_err(failed)?;
    let found = fixture::discover(folder).map_err(failed)?;
    let mut text = format!("Replays per fixture: {iterations}\n");
    let mut fixtures = Vec::new();
    for (index, (name, path)) in found.iter().enumerate() {
        let number = index + 1;
        let parsed = fixture::read(name, path).map_err(failed)?;
        let mut totals = Vec::new();
        let mut runs = Vec::new();
        let mut timings = vec![Vec::new(); parsed.steps.len()];
        for run in 1..=iterations {
            if expired() {
                return Err(timeout());
            }
            let start = Instant::now();
            let result = replay_with_host(&extension, name, &parsed, &expired);
            let elapsed = start.elapsed();
            totals.push(elapsed);
            if expired() {
                return Err(timeout());
            }
            let (replayed, host) = result.map_err(failed)?;
            let helper = host.helper_processor_time(&extension.compiled);
            let cpu = helper.map(|(_, time)| time.as_nanos());
            let peak = helper.and_then(|(pid, _)| peak_footprint(pid));
            drop(host);
            runs.push(
                json!({"wallNs": elapsed.as_nanos(), "finalHelperCpuNs": cpu, "finalHelperPeakBytes": peak}),
            );
            text.push_str(&format!("Fixture {number}, run {run}: {} ns", elapsed.as_nanos()));
            if let Some(cpu) = cpu {
                text.push_str(&format!(", final helper CPU {cpu} ns"));
            }
            if let Some(peak) = peak {
                text.push_str(&format!(", peak footprint {peak} bytes"));
            }
            text.push('\n');
            for (i, step) in replayed.steps.iter().enumerate() {
                if step.problem.is_some() || !step.differences.is_empty() {
                    return Err(Diagnostic::new(
                        "bench-failed",
                        format!(
                            "Fixture {number}, step {} failed. Run `dupin ext test DIR`.",
                            i + 1
                        ),
                    ));
                }
                timings[i].push(step.elapsed);
            }
        }
        let total = summary(&mut totals, &format!("Fixture {number}"), &mut text);
        let mut steps = Vec::new();
        for (i, (step, samples)) in parsed.steps.iter().zip(&mut timings).enumerate() {
            let action = match step.action() {
                Action::Query(_) => "query",
                Action::Select(_) => "select",
                Action::Kind(_) => "kind",
                Action::Activate(_) => "activate",
                Action::Event(..) => "event",
                Action::Back => "back",
                Action::Fill(_) => "fill",
                Action::Submit => "submit",
            };
            let timing = summary(samples, &format!("  {} {action}", i + 1), &mut text);
            steps.push(json!({"action": action, "timing": timing}));
        }
        fixtures.push(json!({"fixture": number, "runs": runs, "total": total, "steps": steps}));
    }
    Ok(Report {
        passed: true,
        json: json!({"passed": true, "iterations": iterations, "fixtures": fixtures}),
        text,
    })
}
