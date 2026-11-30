use std::time::{Duration, Instant};

use dupin_js_engine_bench::{
    BUDGET, Engine, HEAP_LIMIT, JOB_LIMIT, Outcome, QUERY, STACK_LIMIT, Stages, run,
};
use rquickjs::{
    Array, CatchResultExt, Context, Ctx, Function, Module, Object, Runtime, Value, WriteOptions,
    promise::PromiseState,
};

struct QuickJs;

impl Engine for QuickJs {
    const MODES: &'static [&'static str] = &["source", "bytecode"];

    fn prepare(mode: &str, source: &str) -> Vec<u8> {
        if mode == "source" {
            return source.as_bytes().to_vec();
        }
        let runtime = Runtime::new().unwrap();
        Context::full(&runtime).unwrap().with(|ctx| {
            Module::declare(ctx, "main.js", source)
                .unwrap()
                .write(WriteOptions::default())
                .unwrap()
        })
    }

    fn invoke(mode: &str, module: &[u8], query: &str) -> (Outcome, Stages) {
        let mut stages = Stages::default();
        let started = Instant::now();
        let deadline = started + BUDGET;
        let (runtime, context) = engine(Some(deadline));
        stages.setup = started.elapsed();
        let outcome = context.with(|ctx| {
            let mut jobs = 0;
            let started = Instant::now();
            let search = load(&ctx, mode, module, deadline, &mut jobs);
            stages.load = started.elapsed();
            let started = Instant::now();
            let outcome = search.and_then(|search| {
                let value: Value = search
                    .call((query,))
                    .catch(&ctx)
                    .map_err(|error| error.to_string())?;
                rows(&settle(&ctx, value, deadline, &mut jobs)?)
            });
            stages.call = started.elapsed();
            outcome
        });
        let started = Instant::now();
        drop(context);
        drop(runtime);
        stages.teardown = started.elapsed();
        (outcome, stages)
    }

    fn reused(mode: &str, module: &[u8], warmup: usize, samples: usize) -> Vec<Duration> {
        let (_runtime, context) = engine(None);
        context.with(|ctx| {
            let far = Instant::now() + Duration::from_secs(3600);
            let search = load(&ctx, mode, module, far, &mut 0).expect("load");
            (0..warmup + samples)
                .map(|_| {
                    let started = Instant::now();
                    rows(&search.call((QUERY,)).expect("search")).expect("rows");
                    started.elapsed()
                })
                .skip(warmup)
                .collect()
        })
    }
}

fn engine(deadline: Option<Instant>) -> (Runtime, Context) {
    let runtime = Runtime::new().expect("runtime");
    runtime.set_memory_limit(HEAP_LIMIT);
    runtime.set_max_stack_size(STACK_LIMIT);
    if let Some(deadline) = deadline {
        runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() >= deadline)));
    }
    let context = Context::full(&runtime).expect("context");
    (runtime, context)
}

fn load<'js>(
    ctx: &Ctx<'js>,
    mode: &str,
    module: &[u8],
    deadline: Instant,
    jobs: &mut usize,
) -> Result<Function<'js>, String> {
    let declared = if mode == "bytecode" {
        // SAFETY: this process wrote the bytes from the fixture's source.
        unsafe { Module::load(ctx.clone(), module) }
    } else {
        Module::declare(ctx.clone(), "main.js", module)
    };
    let (module, evaluated) = declared
        .and_then(|module| module.eval())
        .catch(ctx)
        .map_err(|error| error.to_string())?;
    settle(ctx, evaluated.into_value(), deadline, jobs)?;
    module.get("search").catch(ctx).map_err(|error| error.to_string())
}

fn settle<'js>(
    ctx: &Ctx<'js>,
    value: Value<'js>,
    deadline: Instant,
    jobs: &mut usize,
) -> Result<Value<'js>, String> {
    let Some(promise) = value.as_promise().cloned() else {
        return Ok(value);
    };
    while matches!(promise.state(), PromiseState::Pending) {
        if *jobs >= JOB_LIMIT {
            return Err("job limit".to_owned());
        }
        if Instant::now() >= deadline {
            return Err("deadline".to_owned());
        }
        if !ctx.execute_pending_job() {
            return Err("never settled".to_owned());
        }
        *jobs += 1;
    }
    promise
        .result::<Value>()
        .expect("settled")
        .catch(ctx)
        .map_err(|error| error.to_string())
}

fn rows(value: &Value) -> Outcome {
    let array: &Array = value.as_array().ok_or("not an array")?;
    array
        .iter::<Object>()
        .map(|row| {
            let row = row.map_err(|error| error.to_string())?;
            for field in ["id", "subtitle", "text"] {
                let _: Option<String> = row.get(field).map_err(|error| error.to_string())?;
            }
            row.get("title").map_err(|error| error.to_string())
        })
        .collect()
}

fn main() {
    run::<QuickJs>();
}
