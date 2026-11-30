use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
    time::{Duration, Instant},
};

use boa_engine::{
    Context, JsNativeError, JsResult, JsString, JsValue, Module, Source,
    builtins::promise::PromiseState,
    context::HostHooks,
    job::{Job, JobExecutor, PromiseJob},
    js_string,
    object::builtins::{JsArray, JsPromise},
};
use dupin_js_engine_bench::{BUDGET, Engine, HEAP_LIMIT, JOB_LIMIT, Outcome, QUERY, Stages, run};

/// The limits Boa offers stand in for the deadline and heap limit it does not have.
const LOOP_ITERATIONS: u64 = 1_000_000;

#[cfg(feature = "mimalloc")]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

struct Boa;

struct Hooks;

impl HostHooks for Hooks {
    fn max_buffer_size(&self, _: &mut Context) -> u64 {
        HEAP_LIMIT as u64
    }
}

#[derive(Default)]
struct Jobs {
    queue: RefCell<VecDeque<PromiseJob>>,
    ran: Cell<usize>,
    deadline: Cell<Option<Instant>>,
}

impl JobExecutor for Jobs {
    fn enqueue_job(self: Rc<Self>, job: Job, _: &mut Context) {
        if let Job::PromiseJob(job) = job {
            self.queue.borrow_mut().push_back(job);
        }
    }

    fn run_jobs(self: Rc<Self>, context: &mut Context) -> JsResult<()> {
        loop {
            let Some(job) = self.queue.borrow_mut().pop_front() else {
                return Ok(());
            };
            if self.ran.get() >= JOB_LIMIT {
                return Err(JsNativeError::error().with_message("job limit").into());
            }
            if self
                .deadline
                .get()
                .is_some_and(|deadline| Instant::now() >= deadline)
            {
                return Err(JsNativeError::error().with_message("deadline").into());
            }
            self.ran.set(self.ran.get() + 1);
            job.call(context)?;
        }
    }
}

impl Engine for Boa {
    /// Boa has no API to write or read compiled bytecode.
    const MODES: &'static [&'static str] = &["source"];

    fn prepare(_: &str, source: &str) -> Vec<u8> {
        source.as_bytes().to_vec()
    }

    fn invoke(_: &str, module: &[u8], query: &str) -> (Outcome, Stages) {
        let mut stages = Stages::default();
        let started = Instant::now();
        let mut context = engine(Some(started + BUDGET));
        stages.setup = started.elapsed();

        let started = Instant::now();
        let loaded = load(&mut context, module);
        stages.load = started.elapsed();

        let started = Instant::now();
        let outcome = loaded
            .and_then(|search| call(&mut context, &search, query))
            .map_err(|error| error.to_string());
        stages.call = started.elapsed();

        let started = Instant::now();
        drop(context);
        // Boa's collector is per thread, so what the context held is freed by a collection.
        boa_engine::gc::force_collect();
        stages.teardown = started.elapsed();
        (outcome, stages)
    }

    fn reused(_: &str, module: &[u8], warmup: usize, samples: usize) -> Vec<Duration> {
        let mut context = engine(None);
        let search = load(&mut context, module).expect("load");
        (0..warmup + samples)
            .map(|_| {
                let started = Instant::now();
                call(&mut context, &search, QUERY).expect("search");
                started.elapsed()
            })
            .skip(warmup)
            .collect()
    }
}

fn engine(deadline: Option<Instant>) -> Context {
    let jobs = Rc::new(Jobs::default());
    jobs.deadline.set(deadline);
    let mut context = Context::builder()
        .job_executor(jobs)
        .host_hooks(Rc::new(Hooks))
        .build()
        .expect("context");
    context
        .runtime_limits_mut()
        .set_loop_iteration_limit(LOOP_ITERATIONS);
    context
}

/// Reads `search` from a global because `Module::namespace` in Boa 0.22.0 keeps the context
/// alive past its drop and a forced collection.
fn load(context: &mut Context, source: &[u8]) -> JsResult<JsValue> {
    let source = [source, b"\nglobalThis.__search = search;"].concat();
    let module = Module::parse(Source::from_bytes(&source), None, context)?;
    let evaluated = module.load_link_evaluate(context);
    settle(context, evaluated)?;
    context.global_object().get(js_string!("__search"), context)
}

fn settle(context: &mut Context, promise: JsPromise) -> JsResult<JsValue> {
    context.run_jobs()?;
    match promise.state() {
        PromiseState::Fulfilled(value) => Ok(value),
        PromiseState::Rejected(error) => Err(boa_engine::JsError::from_opaque(error)),
        PromiseState::Pending => Err(JsNativeError::error().with_message("never settled").into()),
    }
}

fn call(context: &mut Context, search: &JsValue, query: &str) -> JsResult<Vec<String>> {
    let search = search
        .as_callable()
        .ok_or_else(|| JsNativeError::typ().with_message("missing search export"))?;
    let mut value = search.call(&JsValue::undefined(), &[JsString::from(query).into()], context)?;
    if let Some(promise) = value.as_promise() {
        value = settle(context, promise)?;
    }
    let object = value
        .as_object()
        .ok_or_else(|| JsNativeError::typ().with_message("not an array"))?;
    let array = JsArray::from_object(object)?;
    (0..array.length(context)?)
        .map(|index| {
            let row = array.get(index, context)?.to_object(context)?;
            for field in [js_string!("id"), js_string!("subtitle"), js_string!("text")] {
                let field = row.get(field, context)?;
                std::hint::black_box(field.as_string().map(|text| text.to_std_string_lossy()));
            }
            let title = row.get(js_string!("title"), context)?;
            Ok(title.to_string(context)?.to_std_string_lossy())
        })
        .collect()
}

fn main() {
    run::<Boa>();
}
