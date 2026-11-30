use std::time::Duration;

use dupin_js_engine_bench::{Engine, Outcome, Stages, run};

struct Baseline;

/// Links the harness alone, so an engine's size is the difference from this binary.
impl Engine for Baseline {
    const MODES: &'static [&'static str] = &[];

    fn prepare(_: &str, source: &str) -> Vec<u8> {
        source.as_bytes().to_vec()
    }

    fn invoke(_: &str, _: &[u8], _: &str) -> (Outcome, Stages) {
        (Err("no engine".to_owned()), Stages::default())
    }

    fn reused(_: &str, _: &[u8], _: usize, _: usize) -> Vec<Duration> {
        Vec::new()
    }
}

fn main() {
    run::<Baseline>();
}
