use std::{
    env, fs,
    io::Read,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use serde_json::{Value as Json, json};

pub const HEAP_LIMIT: usize = 16 * 1024 * 1024;
pub const STACK_LIMIT: usize = 512 * 1024;
pub const BUDGET: Duration = Duration::from_millis(100);
pub const JOB_LIMIT: usize = 10_000;
pub const QUERY: &str = "pr";
const ROWS: usize = 50;
const WARMUP: usize = 50;
const WORKER_STACK: usize = 2 * 1024 * 1024;
const KILL_AFTER: Duration = Duration::from_secs(10);
const KILL_ABOVE: u64 = 2 * 1024 * 1024 * 1024;
const TOLERANCE: Duration = Duration::from_millis(10);
const HEAP_SLACK: u64 = 8 * 1024 * 1024;

const SEARCH: &str = include_str!("../../../js-runtime/bench/fixtures/search.js");

macro_rules! cases {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_str!(concat!(
            "../../../js-runtime/bench/fixtures/containment/", $name, ".js"
        )))),*]
    };
}

const CASES: &[(&str, &str)] = cases![
    "busy-loop",
    "busy-module-body",
    "busy-async-job",
    "heap-object-spike",
    "heap-string-repeat",
    "heap-string-doubling",
    "heap-array-fill",
    "heap-typed-array",
    "stack-recursion",
    "stack-json-parse",
    "stack-json-stringify",
    "promise-chain-storm",
    "promise-fanout-storm",
    "regexp-backtracking",
    "native-string-search",
    "native-array-sort",
];

#[derive(Clone, Copy, Default)]
pub struct Stages {
    pub setup: Duration,
    pub load: Duration,
    pub call: Duration,
    pub teardown: Duration,
}

impl Stages {
    fn total(&self) -> Duration {
        self.setup + self.load + self.call + self.teardown
    }
}

/// The titles `search` returned, or why it did not return.
pub type Outcome = Result<Vec<String>, String>;

pub trait Engine {
    const MODES: &'static [&'static str];
    /// What `mode` loads: the source itself, or bytecode written from it.
    fn prepare(mode: &str, source: &str) -> Vec<u8>;
    /// A fresh engine, one module, one `search` call, then teardown.
    fn invoke(mode: &str, module: &[u8], query: &str) -> (Outcome, Stages);
    /// Times `samples` calls in one engine, after `WARMUP` discarded ones.
    fn reused(mode: &str, module: &[u8], warmup: usize, samples: usize) -> Vec<Duration>;
}

fn search_source() -> String {
    let adjectives = [
        "amber", "brisk", "cobalt", "dusty", "eager", "frosty", "gentle", "hollow", "ivory", "jolly", "keen",
        "lunar", "mellow", "nimble", "olive", "proud", "quiet", "rapid", "silver", "tidal",
    ];
    let nouns = [
        "anchor", "beacon", "canyon", "delta", "ember", "falcon", "garden", "harbor", "island", "jungle",
        "kettle", "lantern", "meadow", "nebula", "orchard", "prairie", "quarry", "river", "summit",
        "thicket",
    ];
    let capitalize = |word: &str| format!("{}{}", word[..1].to_uppercase(), &word[1..]);
    let data: Vec<Json> = adjectives
        .iter()
        .flat_map(|adjective| {
            nouns.iter().map(move |noun| {
                let id = format!("{adjective}-{noun}");
                json!({
                    "id": id,
                    "title": format!("{} {}", capitalize(adjective), capitalize(noun)),
                    "subtitle": format!("~/Projects/{id}"),
                    "path": format!("/Users/example/Projects/{id}"),
                })
            })
        })
        .collect();
    format!("const DATA = {};\n{SEARCH}", Json::Array(data))
}

fn on_worker<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    thread::Builder::new()
        .stack_size(WORKER_STACK)
        .spawn(work)
        .expect("spawn worker")
        .join()
        .expect("worker panicked")
}

fn millis(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

fn summary(samples: impl Iterator<Item = Duration>) -> Json {
    let mut samples: Vec<f64> = samples.map(millis).collect();
    samples.sort_by(f64::total_cmp);
    let rank = |p: f64| samples[((p / 100.0 * samples.len() as f64).ceil() as usize).max(1) - 1];
    json!({"count": samples.len(), "p50_ms": rank(50.0), "p95_ms": rank(95.0), "p99_ms": rank(99.0)})
}

fn footprint(pid: i32) -> Option<(u64, u64)> {
    let mut info: libc::rusage_info_v4 = unsafe { std::mem::zeroed() };
    let status = unsafe {
        libc::proc_pid_rusage(
            pid,
            libc::RUSAGE_INFO_V4,
            (&raw mut info).cast::<libc::rusage_info_t>(),
        )
    };
    (status == 0).then_some((info.ri_phys_footprint, info.ri_lifetime_max_phys_footprint))
}

fn own_footprint() -> (u64, u64) {
    footprint(unsafe { libc::getpid() }).expect("own footprint")
}

struct Child {
    output: Option<Json>,
    ended: String,
    wall: Duration,
    peak: u64,
}

fn run_child(args: &[&str]) -> Child {
    let started = Instant::now();
    let mut child = Command::new(env::current_exe().expect("current exe"))
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn child");
    let pid = child.id() as i32;
    let mut peak = 0;
    let killed = loop {
        peak = peak.max(footprint(pid).map_or(0, |(_, peak)| peak));
        if child.try_wait().expect("wait for child").is_some() {
            break None;
        }
        if peak > KILL_ABOVE {
            break Some("killed above 2 GiB");
        }
        if started.elapsed() >= KILL_AFTER {
            break Some("killed after 10 s");
        }
        thread::sleep(Duration::from_micros(200));
    };
    if killed.is_some() {
        child.kill().expect("kill child");
    }
    let status = child.wait().expect("reap child");
    let wall = started.elapsed();
    let (mut stdout, mut stderr) = (String::new(), String::new());
    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut stdout)
        .expect("stdout");
    child.stderr.take().unwrap().read_to_string(&mut stderr).ok();
    let last = stderr
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("")
        .to_owned();
    Child {
        output: serde_json::from_str(stdout.trim()).ok(),
        ended: match killed {
            Some(reason) => reason.to_owned(),
            None => format!("{status} {last}").trim().to_owned(),
        },
        wall,
        peak,
    }
}

fn cold(dir: &str, mode: &str, runs: usize) -> Json {
    let path = format!("{dir}/{mode}");
    let outputs: Vec<(Json, Duration)> = (0..runs)
        .map(|_| {
            let child = run_child(&["cold-child", mode, &path]);
            (
                child
                    .output
                    .unwrap_or_else(|| panic!("cold child: {}", child.ended)),
                child.wall,
            )
        })
        .collect();
    let first = outputs
        .iter()
        .map(|(value, _)| Duration::from_secs_f64(value["first_ms"].as_f64().unwrap() / 1000.0));
    json!({"main_to_rows": summary(first), "spawn_to_exit": summary(outputs.iter().map(|(_, wall)| *wall))})
}

fn contain() -> Vec<Json> {
    CASES
        .iter()
        .map(|(name, _)| {
            let child = run_child(&["contain-child", name]);
            let elapsed = child.output.as_ref().and_then(|value| value["elapsed_ms"].as_f64());
            let idle = child.output.as_ref().and_then(|value| value["idle_bytes"].as_u64()).unwrap_or(0);
            let own_peak = child.output.as_ref().and_then(|value| value["peak_bytes"].as_u64()).unwrap_or(0);
            let peak = child.peak.max(own_peak).saturating_sub(idle);
            let in_time = elapsed.is_some_and(|ms| ms <= millis(BUDGET + TOLERANCE));
            json!({
                "case": name,
                "outcome": child.output.as_ref().map_or(child.ended.clone(), |value| value["outcome"].as_str().unwrap().to_owned()),
                "elapsed_ms": elapsed,
                "process_wall_ms": millis(child.wall),
                "peak_over_idle_bytes": peak,
                "pass": in_time && peak <= HEAP_LIMIT as u64 + HEAP_SLACK,
            })
        })
        .collect()
}

fn check(outcome: &Outcome) {
    assert_eq!(outcome.as_ref().expect("search").len(), ROWS);
}

pub fn run<E: Engine + 'static>() {
    let started = Instant::now();
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let output = match args.as_slice() {
        ["all", samples, runs] => all::<E>(samples.parse().expect("samples"), runs.parse().expect("runs")),
        ["cold-child", mode, path] => {
            let (mode, module) = ((*mode).to_owned(), fs::read(path).expect("module"));
            check(&on_worker(move || E::invoke(&mode, &module, QUERY).0));
            json!({"first_ms": millis(started.elapsed())})
        }
        ["footprint-child", mode, path] => {
            let (mode, module) = ((*mode).to_owned(), fs::read(path).expect("module"));
            let idle = own_footprint().0;
            on_worker(move || {
                check(&E::invoke(&mode, &module, QUERY).0);
                let (after, one) = own_footprint();
                for _ in 1..1000 {
                    check(&E::invoke(&mode, &module, QUERY).0);
                }
                let (end, peak) = own_footprint();
                json!({
                    "idle_bytes": idle,
                    "peak_over_idle_one_call_bytes": one.saturating_sub(idle),
                    "after_one_call_over_idle_bytes": after.saturating_sub(idle),
                    "after_1000_calls_over_idle_bytes": end.saturating_sub(idle),
                    "peak_over_idle_1000_calls_bytes": peak.saturating_sub(idle),
                })
            })
        }
        ["contain-child", name] => {
            let source = CASES.iter().find(|(case, _)| case == name).expect("case").1;
            let idle = own_footprint().0;
            let (outcome, stages) = on_worker(move || E::invoke("source", source.as_bytes(), "query"));
            json!({
                "outcome": outcome.map_or_else(|error| error, |rows| format!("returned {} rows", rows.len())).chars().take(160).collect::<String>(),
                "elapsed_ms": millis(stages.total() - stages.teardown),
                "idle_bytes": idle,
                "peak_bytes": own_footprint().1,
            })
        }
        _ => {
            eprintln!("usage: all <samples> <cold runs>");
            std::process::exit(2);
        }
    };
    println!("{output}");
}

fn all<E: Engine + 'static>(samples: usize, runs: usize) -> Json {
    let dir = env::temp_dir().join(format!("dupin-js-engine-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp dir");
    let dir = dir.to_str().expect("utf-8 path");
    let source = search_source();
    let modes: serde_json::Map<String, Json> = E::MODES
        .iter()
        .map(|&mode| {
            let module = E::prepare(mode, &source);
            fs::write(format!("{dir}/{mode}"), &module).expect("write module");
            let (warm, reused) = on_worker({
                let module = module.clone();
                move || {
                    for _ in 0..WARMUP {
                        check(&E::invoke(mode, &module, QUERY).0);
                    }
                    let warm: Vec<Stages> = (0..samples)
                        .map(|_| {
                            let (outcome, stages) = E::invoke(mode, &module, QUERY);
                            check(&outcome);
                            stages
                        })
                        .collect();
                    (warm, E::reused(mode, &module, WARMUP, samples))
                }
            });
            let pick = |f: fn(&Stages) -> Duration| summary(warm.iter().map(f));
            let path = format!("{dir}/{mode}");
            let footprint = run_child(&["footprint-child", mode, &path]);
            let value = json!({
                "module_bytes": module.len(),
                "fresh_engine": {
                    "total": pick(Stages::total),
                    "setup": pick(|s| s.setup),
                    "load": pick(|s| s.load),
                    "call": pick(|s| s.call),
                    "teardown": pick(|s| s.teardown),
                },
                "reused_engine_call": summary(reused.into_iter()),
                "cold": cold(dir, mode, runs),
                "footprint": footprint.output.unwrap_or_else(|| json!({"ended": footprint.ended, "peak_bytes": footprint.peak})),
            });
            (mode.to_owned(), value)
        })
        .collect();
    let containment = contain();
    fs::remove_dir_all(dir).ok();
    json!({
        "samples": samples,
        "cold_runs": runs,
        "modes": modes,
        "containment_passed": containment.iter().filter(|case| case["pass"] == true).count(),
        "containment": containment,
    })
}
