use std::cell::Cell;
use std::fs;

use serde_json::json;

use super::*;
use crate::extensions::ACTION_DEADLINE;
use dupin_extension_bridge::Trigger;

fn scaffolded(template: dupin_ext_sdk::Template) -> (tempfile::TempDir, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let package = root.path().join("greeter");
    dupin_ext_sdk::scaffold(&package, template).unwrap();
    (root, package)
}

fn write_fixture(package: &Path, name: &str, fixture: Value) {
    fs::write(package.join("fixtures").join(name), fixture.to_string()).unwrap();
}

fn steps(report: &Report, fixture: usize) -> &Vec<Value> {
    report.json["fixtures"][fixture]["steps"].as_array().unwrap()
}

#[test]
fn a_scaffolded_package_passes_its_own_fixture() {
    dupin_extension_host::skip_inside_a_sandbox!();
    for template in [
        dupin_ext_sdk::Template::JavaScript,
        dupin_ext_sdk::Template::TypeScript,
        dupin_ext_sdk::Template::Catalogue,
        dupin_ext_sdk::Template::Action,
    ] {
        let (_root, package) = scaffolded(template);
        let report = test(&package, false, &|| false).unwrap();
        assert!(report.passed, "{}", report.text);
        assert_eq!(report.json["package"], "greeter");
        assert_eq!(
            report.text,
            "ok fixtures/search.json\n1 fixture: 1 passed, 0 failed\n"
        );
        let steps = steps(&report, 0);
        if template == dupin_ext_sdk::Template::Catalogue {
            assert_eq!(steps[1]["outcome"]["effect"]["copy"], "→");
            continue;
        }
        if template == dupin_ext_sdk::Template::Action {
            assert_eq!(steps[1]["outcome"]["toasts"], json!(["2 words"]));
            continue;
        }
        assert_eq!(steps[0]["action"], r#"query "Dupin""#);
        assert_eq!(
            steps[1]["outcome"],
            json!({ "effect": { "copy": "Hello, Dupin!" } })
        );
    }
}

#[test]
fn cancelling_during_the_only_step_is_an_error_rather_than_a_failing_fixture() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = scaffolded(dupin_ext_sdk::Template::JavaScript);
    write_fixture(
        &package,
        "search.json",
        json!({"fixture": 1, "steps": [{"query": "Dupin"}]}),
    );
    let path = package.join("fixtures/search.json");
    let before = fs::read_to_string(&path).unwrap();
    let polls = Cell::new(0);
    let during_the_step = || {
        polls.set(polls.get() + 1);
        polls.get() >= 3
    };
    let error = test(&package, true, &during_the_step).err().unwrap();
    assert_eq!(error.code, "cancelled");
    assert_eq!(fs::read_to_string(&path).unwrap(), before);
}

#[test]
fn a_replay_cancelled_before_a_step_does_not_run_it() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = scaffolded(dupin_ext_sdk::Template::JavaScript);
    let extension = load_folder(&package).unwrap();
    let fixture = dupin_ext_sdk::fixture::parse(
        "fixtures/search.json",
        json!({"fixture": 1, "steps": [{"query": "Dupin"}]})
            .to_string()
            .as_bytes(),
    )
    .unwrap();
    let asked = Cell::new(false);
    let only_the_first_time = || !asked.replace(true);
    let error = replay(&extension, "fixtures/search.json", &fixture, &only_the_first_time)
        .err()
        .unwrap();
    assert_eq!(error.code, "cancelled");
}

#[test]
fn benchmark_times_only_passing_replays_and_keeps_fixture_contents_private() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = scaffolded(dupin_ext_sdk::Template::JavaScript);
    for count in [0, 21] {
        assert_eq!(bench(&package, count).err().unwrap().code, "invalid-iterations");
    }
    let report = bench(&package, 2).unwrap();
    assert_eq!(report.json["iterations"], 2);
    let runs = report.json["fixtures"][0]["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 2);
    for run in runs {
        assert!(run["wallNs"].as_u64().unwrap() > 0);
        #[cfg(target_os = "macos")]
        {
            assert!(run["finalHelperCpuNs"].as_u64().unwrap() > 0);
            assert!(run["finalHelperPeakBytes"].as_u64().unwrap() > 0);
        }
    }
    let measured = steps(&report, 0);
    assert_eq!(measured[0]["action"], "query");
    assert_eq!(measured[1]["action"], "activate");
    let timing = &measured[0]["timing"];
    assert!(timing["p95Ns"].as_u64().unwrap() >= timing["p50Ns"].as_u64().unwrap());
    assert!(!report.json.to_string().contains("Dupin"));
    assert!(!report.text.contains("Dupin"));
    write_fixture(
        &package,
        "search.json",
        json!({"fixture": 1, "steps": [{"query": "private", "expect": {"rows": []}}]}),
    );
    let error = bench(&package, 1).err().unwrap();
    assert_eq!(error.code, "bench-failed");
    assert!(!error.to_string().contains("private"));
}

#[test]
fn a_mismatch_fails_with_the_path_and_both_values_and_update_rewrites_it() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = scaffolded(dupin_ext_sdk::Template::JavaScript);
    let main = package.join("src/main.js");
    let source = fs::read_to_string(&main).unwrap();
    fs::write(&main, source.replace("`Hello, ${name}!`", "`Hi, ${name}!`")).unwrap();

    let report = test(&package, false, &|| false).unwrap();
    assert!(!report.passed);
    assert_eq!(
        report.text,
        concat!(
            "FAIL fixtures/search.json\n",
            "  step 1, query \"Dupin\":\n",
            "    rows[0].actions[0].copy: expected \"Hello, Dupin!\", got \"Hi, Dupin!\"\n",
            "    rows[0].title: expected \"Hello, Dupin!\", got \"Hi, Dupin!\"\n",
            "  step 2, activate \"Copy\":\n",
            "    effect.copy: expected \"Hello, Dupin!\", got \"Hi, Dupin!\"\n",
            "1 fixture: 0 passed, 1 failed\n",
        )
    );
    assert_eq!(
        steps(&report, 0)[0]["differences"][1],
        json!({ "path": "rows[0].title", "expected": "Hello, Dupin!", "actual": "Hi, Dupin!" })
    );

    let fixture = package.join("fixtures/search.json");
    let updated = test(&package, true, &|| false).unwrap();
    assert!(updated.passed, "{}", updated.text);
    assert_eq!(updated.json["fixtures"][0]["updated"], true);
    assert!(fs::read_to_string(&fixture).unwrap().contains("\"Hi, Dupin!\""));
    assert!(test(&package, false, &|| false).unwrap().passed);
    let again = test(&package, true, &|| false).unwrap();
    assert_eq!(again.json["fixtures"][0]["updated"], false);
}

#[test]
fn a_catalogue_first_replay_keeps_the_local_rows_beside_a_failed_search() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = scaffolded(dupin_ext_sdk::Template::JavaScript);
    let manifest = package.join("package.json");
    let mut declared: Value = serde_json::from_str(&fs::read_to_string(&manifest).unwrap()).unwrap();
    declared["dupin"]["catalogueFirst"] = json!(true);
    fs::write(&manifest, declared.to_string()).unwrap();
    fs::write(
        package.join("src/main.js"),
        "export const items = () => [{ id: 'a', title: 'Alpha docs' }];\n\
         export const search = () => { throw new Error('offline'); };\n",
    )
    .unwrap();
    write_fixture(
        &package,
        "search.json",
        json!({ "fixture": 1, "steps": [{ "query": "docs" }] }),
    );

    let report = test(&package, true, &|| false).unwrap();
    let outcome = &steps(&report, 0)[0]["outcome"];
    assert_eq!(outcome["rows"][0]["title"], "Alpha docs", "{}", report.text);
    assert_eq!(outcome["error"]["code"], "search-threw");
}

#[test]
fn errors_steps_that_cannot_run_and_broken_fixtures_are_reported_apart() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = scaffolded(dupin_ext_sdk::Template::JavaScript);
    let main = package.join("src/main.js");
    let source = fs::read_to_string(&main).unwrap();
    fs::write(
        &main,
        source.replace(
            "if (!name) return [];",
            "if (!name) return [];\n\tif (name === 'boom') throw new Error('boom');",
        ),
    )
    .unwrap();
    write_fixture(
        &package,
        "boom.json",
        json!({ "fixture": 1, "steps": [{ "query": "boom", "expect": { "rows": [], "error": { "code": "search-threw" } } }] }),
    );
    write_fixture(
        &package,
        "missing-row.json",
        json!({ "fixture": 1, "steps": [{ "query": "x" }, { "select": 3 }, { "activate": "Copy" }] }),
    );
    write_fixture(
        &package,
        "unknown.json",
        json!({ "fixture": 1, "steps": [{ "type": "x" }] }),
    );

    let report = test(&package, true, &|| false).unwrap();
    assert!(!report.passed);
    let fixtures = report.json["fixtures"].as_array().unwrap();
    let names: Vec<&str> = fixtures.iter().map(|f| f["file"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        [
            "fixtures/boom.json",
            "fixtures/missing-row.json",
            "fixtures/search.json",
            "fixtures/unknown.json"
        ]
    );

    let boom = &fixtures[0]["steps"][0]["outcome"]["error"];
    assert_eq!(boom["code"], "search-threw");
    assert_eq!(
        (boom["file"].as_str(), boom["line"].as_u64()),
        (Some("src/main.js"), Some(10))
    );

    assert_eq!(fixtures[1]["passed"], false);
    assert_eq!(fixtures[1]["updated"], false);
    let missing = fixtures[1]["steps"].as_array().unwrap();
    assert_eq!(missing.len(), 2, "replay stops at the step that can't run");
    assert_eq!(
        missing[1]["problem"],
        "there is no row 3 to select; the answer has 1 row"
    );

    assert_eq!(fixtures[3]["diagnostic"]["code"], "invalid-fixture");
    assert!(
        report
            .text
            .contains("FAIL fixtures/unknown.json\n  fixtures/unknown.json:"),
        "{}",
        report.text
    );
    assert!(
        report.text.ends_with("4 fixtures: 2 passed, 2 failed\n"),
        "{}",
        report.text
    );
}

#[test]
fn the_fixture_fixes_the_clock_seed_and_time_zone() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = scaffolded(dupin_ext_sdk::Template::JavaScript);
    fs::write(
        package.join("src/main.js"),
        "export function search() {\n\tconst now = new Date();\n\treturn [{ title: `${now.toISOString()} ${now.getHours()}:${now.getMinutes()} ${Math.random()}` }];\n}\n",
    )
    .unwrap();
    fs::remove_file(package.join("fixtures/search.json")).unwrap();
    let fixture = |zone: &str, seed: u32| {
        json!({
            "fixture": 1,
            "environment": { "now": "2026-06-01T12:30:00Z", "seed": seed, "timeZone": zone },
            "steps": [{ "query": "now" }],
        })
    };
    let title = |report: &Report| {
        steps(report, 0)[0]["outcome"]["rows"][0]["title"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    write_fixture(&package, "clock.json", fixture("Asia/Tokyo", 1));
    let tokyo = title(&test(&package, false, &|| false).unwrap());
    assert!(tokyo.starts_with("2026-06-01T12:30:00.000Z 21:30 0."), "{tokyo}");
    assert_eq!(tokyo, title(&test(&package, false, &|| false).unwrap()));
    write_fixture(&package, "clock.json", fixture("Europe/London", 1));
    let london = title(&test(&package, false, &|| false).unwrap());
    assert!(london.starts_with("2026-06-01T12:30:00.000Z 13:30 "), "{london}");
    assert_eq!(tokyo.rsplit(' ').next(), london.rsplit(' ').next());
    write_fixture(&package, "clock.json", fixture("Europe/London", 2));
    assert_ne!(london, title(&test(&package, false, &|| false).unwrap()));

    write_fixture(&package, "clock.json", fixture("Nowhere/Atlantis", 1));
    let report = test(&package, false, &|| false).unwrap();
    assert_eq!(
        report.json["fixtures"][0]["diagnostic"]["field"],
        "environment.timeZone"
    );
}

fn capable(capabilities: Value, main: &str) -> (tempfile::TempDir, PathBuf) {
    let (root, package) = scaffolded(dupin_ext_sdk::Template::JavaScript);
    let manifest = package.join("package.json");
    let mut json: Value = serde_json::from_str(&fs::read_to_string(&manifest).unwrap()).unwrap();
    json["dupin"]["capabilities"] = capabilities;
    fs::write(&manifest, json.to_string()).unwrap();
    fs::write(package.join("src/main.js"), main).unwrap();
    fs::remove_file(package.join("fixtures/search.json")).unwrap();
    (root, package)
}

fn only_title(report: &Report) -> String {
    let steps = steps(report, 0);
    assert!(
        report.passed || steps.iter().all(|step| step["problem"].is_null()),
        "{}",
        report.text
    );
    steps[0]["outcome"]["rows"][0]["title"]
        .as_str()
        .unwrap_or_else(|| panic!("{}", report.text))
        .to_owned()
}

#[test]
fn host_requests_are_answered_from_the_fixture_through_the_broker() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = capable(
        json!({
            "http": [{ "origin": "https://example.com", "methods": ["GET"] }],
            "files": { "notes": { "kind": "directory", "access": ["read", "list"] } },
            "dictionary": ["lookup"],
            "clipboard": ["read"],
        }),
        "import { http, files, dictionary, clipboard } from 'dupin';\n\
         const settle = async (work) => { try { return String(await work()); } catch (error) { return error.code; } };\n\
         export async function search() {\n\
         \tconst reached = ['fetch', 'XMLHttpRequest', 'WebSocket', 'require', 'process', 'std', 'os', 'scriptArgs', 'setTimeout']\n\
         \t\t.filter((name) => typeof globalThis[name] !== 'undefined');\n\
         \tconst parts = [\n\
         \t\treached.join(',') || 'nothing',\n\
         \t\tawait settle(async () => (await http.fetch('https://example.com/')).text()),\n\
         \t\tawait settle(async () => (await http.fetch('https://example.com/elsewhere')).text()),\n\
         \t\tawait settle(async () => (await http.fetch('https://api.github.com/')).text()),\n\
         \t\tawait settle(async () => (await http.fetch('https://example.com/', { method: 'POST' })).text()),\n\
         \t\tawait settle(() => files.readText('notes', 'today.md')),\n\
         \t\tawait settle(async () => (await files.list('notes')).map((entry) => entry.name).join('+')),\n\
         \t\tawait settle(() => files.readText('notes', '../outside.md')),\n\
         \t\tawait settle(async () => (await dictionary.lookup('run'))[0].headword),\n\
         \t\tawait settle(async () => (await dictionary.lookup('walk')).length),\n\
         \t\tawait settle(() => clipboard.readText()),\n\
         \t];\n\
         \treturn [{ title: parts.join(' | ') }];\n\
         }\n",
    );
    write_fixture(
        &package,
        "services.json",
        json!({
            "fixture": 1,
            "replies": {
                "http": [{ "request": { "url": "https://example.com/" }, "response": { "body": "from the fixture" } }],
                "files": { "notes": { "today.md": "# Today", "archive/old.md": "old" } },
                "dictionary": { "run": [{ "headword": "run" }] },
                "clipboard": { "type": "text", "text": "copied" },
            },
            "steps": [{ "query": "x" }],
        }),
    );
    let title = only_title(&test(&package, false, &|| false).unwrap());
    assert_eq!(
        title.split(" | ").collect::<Vec<_>>(),
        [
            "nothing",
            "from the fixture",
            "network",
            "undeclared",
            "out-of-scope",
            "# Today",
            "archive+today.md",
            "invalid",
            "run",
            "unavailable",
            "needs-activation",
        ]
    );

    write_fixture(
        &package,
        "services.json",
        json!({
            "fixture": 1,
            "replies": { "consent": { "http:https://example.com": "deny", "files:notes": "pending" } },
            "steps": [{ "query": "x" }],
        }),
    );
    let denied = only_title(&test(&package, false, &|| false).unwrap());
    assert_eq!(
        denied.split(" | ").collect::<Vec<_>>(),
        [
            "nothing",
            "revoked",
            "revoked",
            "undeclared",
            "out-of-scope",
            "needs-consent",
            "needs-consent",
            "invalid",
            "unavailable",
            "unavailable",
            "needs-activation",
        ]
    );

    write_fixture(
        &package,
        "services.json",
        json!({ "fixture": 1, "replies": { "consent": { "exec:anything": "allow" } }, "steps": [{ "query": "x" }] }),
    );
    let report = test(&package, false, &|| false).unwrap();
    assert_eq!(
        report.json["fixtures"][0]["diagnostic"]["field"],
        "replies.consent.exec:anything"
    );
}

#[test]
fn actions_events_storage_and_the_clipboard_are_replayed_and_recorded() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = capable(
        json!({ "storage": { "quotaBytes": 4096 }, "clipboard": ["write", "watch"] }),
        "import { storage, clipboard } from 'dupin';\n\
         async function find(key) {\n\
         \tconst { records } = await storage.list();\n\
         \treturn records.find((record) => key in record.data);\n\
         }\n\
         export async function search() {\n\
         \tconst count = (await find('count'))?.data.count ?? 0;\n\
         \tconst last = (await find('last'))?.data.last ?? 'none';\n\
         \treturn [{ title: `count ${count}, last ${last}`, actions: [{ title: 'Bump', run: 'bump', data: { by: 2 } }] }];\n\
         }\n\
         export const actions = {\n\
         \tasync bump(data) {\n\
         \t\tconst old = await find('count');\n\
         \t\tconst count = (old?.data.count ?? 0) + data.by;\n\
         \t\tif (old) await storage.delete(old.id);\n\
         \t\tawait storage.put({ count });\n\
         \t\tawait clipboard.writeText(String(count));\n\
         \t\treturn { type: 'toast', text: `now ${count}` };\n\
         \t},\n\
         };\n\
         export const events = {\n\
         \tasync clipboard(event) {\n\
         \t\tawait storage.put({ last: event.text });\n\
         \t},\n\
         };\n",
    );
    write_fixture(
        &package,
        "actions.json",
        json!({
            "fixture": 1,
            "replies": { "storage": [{ "count": 1 }] },
            "steps": [
                { "query": "x" },
                { "activate": "Bump" },
                { "event": "clipboard", "data": { "type": "text", "text": "elsewhere" } },
                { "query": "x" },
            ],
        }),
    );
    let report = test(&package, false, &|| false).unwrap();
    assert!(report.passed, "{}", report.text);
    let steps = steps(&report, 0);
    assert_eq!(steps[0]["outcome"]["rows"][0]["title"], "count 1, last none");
    assert_eq!(
        steps[1]["outcome"],
        json!({
            "effect": { "run": { "action": "bump", "data": { "by": 2 } } },
            "toasts": ["now 3"],
            "clipboard": ["3"],
            "storage": [{ "count": 3 }],
        })
    );
    assert_eq!(
        steps[2]["outcome"],
        json!({ "storage": [{ "count": 3 }, { "last": "elsewhere" }] })
    );
    assert_eq!(steps[3]["outcome"]["rows"][0]["title"], "count 3, last elsewhere");
}

const CLIPS: &str = "import { storage, items as catalogue } from 'dupin';\n\
     const row = (record) => ({ id: record.id, title: record.data.text, text: record.data.text });\n\
     export async function items(ctx) {\n\
     \tconst { records } = await storage.list({ limit: 3 });\n\
     \tconst seen = records.findIndex((record) => record.id === ctx.cursor);\n\
     \tconst cursor = records[0]?.id;\n\
     \tif (ctx.reason !== 'invalidated' || seen < 0) {\n\
     \t\treturn { items: [...records].reverse().map(row), cursor, ttl: 3600 };\n\
     \t}\n\
     \treturn { type: 'update', append: records.slice(0, seen).reverse().map(row), cursor, ttl: 3600 };\n\
     }\n\
     export const events = {\n\
     \tasync clipboard(change) {\n\
     \t\tif (change.type !== 'text') return;\n\
     \t\tawait storage.put({ text: change.text });\n\
     \t\tcatalogue.invalidate();\n\
     \t},\n\
     };\n";

#[test]
fn a_catalogue_is_replayed_with_its_host_requests_and_updates_and_matched_natively() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = capable(
        json!({ "storage": { "quotaBytes": 4096 }, "clipboard": ["watch"] }),
        CLIPS,
    );
    write_fixture(
        &package,
        "history.json",
        json!({
            "fixture": 1,
            "replies": { "storage": [{ "text": "first copy" }, { "text": "shopping list" }] },
            "steps": [
                { "query": "" },
                { "event": "clipboard", "data": { "type": "text", "text": "second copy" } },
                { "event": "clipboard", "data": { "type": "image" } },
                { "query": "copy" },
                { "select": 1 },
                { "activate": "Copy" },
            ],
        }),
    );
    let report = test(&package, false, &|| false).unwrap();
    assert!(report.passed, "{}\n{:#}", report.text, report.json);
    let replayed = steps(&report, 0);
    let titles = |step: &Value| -> Vec<String> {
        step["outcome"]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["title"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(titles(&replayed[0]), ["first copy", "shopping list"]);
    assert_eq!(replayed[1]["outcome"]["invalidated"], true);
    assert_eq!(
        replayed[1]["outcome"]["storage"],
        json!([{ "text": "first copy" }, { "text": "shopping list" }, { "text": "second copy" }])
    );
    assert_eq!(
        replayed[2]["outcome"],
        json!({}),
        "an ignored copy changes nothing"
    );
    assert_eq!(titles(&replayed[3]), ["first copy", "second copy"]);
    assert_eq!(replayed[5]["outcome"]["effect"], json!({ "copy": "second copy" }));

    write_fixture(
        &package,
        "history.json",
        json!({
            "fixture": 1,
            "replies": { "consent": { "storage": "pending" } },
            "steps": [{ "query": "" }],
        }),
    );
    let refused = test(&package, false, &|| false).unwrap();
    let error = &steps(&refused, 0)[0]["outcome"]["error"];
    assert_eq!(error["code"], "items-threw", "{error}");
    assert!(
        error["message"].as_str().unwrap().contains("first"),
        "a catalogue's request needs consent as a search's does: {error}"
    );
}

#[test]
fn clipboard_history_keeps_appending_once_storage_holds_more_than_it_lists() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = capable(
        json!({ "storage": { "quotaBytes": 4096 }, "clipboard": ["watch"] }),
        CLIPS,
    );
    let copy = |text: &str| json!({ "event": "clipboard", "data": { "type": "text", "text": text } });
    write_fixture(
        &package,
        "full.json",
        json!({
            "fixture": 1,
            "replies": { "storage": [{ "text": "one" }, { "text": "two" }, { "text": "three" }] },
            "steps": [{ "query": "" }, copy("four"), copy("five"), { "query": "" }],
        }),
    );
    let report = test(&package, false, &|| false).unwrap();
    assert!(report.passed, "{}\n{:#}", report.text, report.json);
    let replayed = steps(&report, 0);
    let titles = |step: &Value| -> Vec<String> {
        step["outcome"]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["title"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(titles(&replayed[0]), ["one", "two", "three"]);
    assert_eq!(
        titles(&replayed[3]),
        ["one", "two", "three", "four", "five"],
        "copies past a full page still reach the catalogue"
    );
}

#[test]
fn a_render_answers_host_requests_from_the_fixture_it_renders() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = capable(
        json!({ "storage": { "quotaBytes": 4096 }, "clipboard": ["watch"] }),
        CLIPS,
    );
    let fixture = package.join("fixtures/history.json");
    fs::write(
        &fixture,
        json!({
            "fixture": 1,
            "replies": { "storage": [{ "text": "from the fixture" }] },
            "steps": [{ "query": "" }],
        })
        .to_string(),
    )
    .unwrap();
    let extension = load_folder(&package).unwrap();
    let headless = services::Headless::open(services::HeadlessFixture {
        fixture,
        name: extension.id.clone(),
        revision: extension.revision.as_str().to_owned(),
        events: Vec::new(),
    })
    .unwrap();
    let bridge = dupin_extension_bridge::Bridge::new(
        dupin_extension_bridge::Broker::new(Default::default(), Default::default()),
        None,
        headless.services(),
    );
    bridge.install(
        &extension.package,
        extension.revision.clone(),
        extension.capabilities.clone(),
    );
    headless.grant(&bridge, &extension);
    let call = bridge.call(&extension.package, Trigger::Query);
    let batches = extension
        .catalogue(
            "",
            10,
            crate::extensions::deadline_in(QUERY_DEADLINE),
            &call,
            crate::extensions::Role::Keyword,
            None,
        )
        .unwrap();
    let titles: Vec<&str> = batches
        .iter()
        .flat_map(|batch| &batch.items)
        .map(|item| item.display_title())
        .collect();
    assert_eq!(titles, ["from the fixture"]);
}

#[test]
fn context_is_answered_from_the_fixture_and_only_what_it_holds() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = capable(
        json!({ "context": ["frontmost", "document"] }),
        "import { context } from 'dupin';\n\
         const settle = async (work) => { try { return JSON.stringify(await work()); } catch (error) { return error.code; } };\n\
         export async function search() {\n\
         \treturn [{ title: `${await settle(() => context.frontmost())} | ${await settle(() => context.document())}` }];\n\
         }\n",
    );
    for (replies, title) in [
        (
            json!({ "context": { "frontmost": { "name": "Zed", "bundleId": "dev.zed.Zed", "pid": 501 }, "document": { "path": "/Users/me/dupin/README.md" } } }),
            r#"{"bundleId":"dev.zed.Zed","name":"Zed","pid":501} | {"path":"/Users/me/dupin/README.md"}"#,
        ),
        (
            json!({ "context": { "frontmost": { "name": "Terminal", "bundleId": "com.apple.Terminal", "pid": 7 } } }),
            r#"{"bundleId":"com.apple.Terminal","name":"Terminal","pid":7} | null"#,
        ),
        (
            json!({ "context": { "document": { "path": "relative/README.md" } } }),
            "null | null",
        ),
        (json!({}), "unavailable | unavailable"),
        (
            json!({ "context": {}, "consent": { "context:document": "deny" } }),
            "null | revoked",
        ),
    ] {
        write_fixture(
            &package,
            "context.json",
            json!({ "fixture": 1, "replies": replies, "steps": [{ "query": "x" }] }),
        );
        assert_eq!(only_title(&test(&package, false, &|| false).unwrap()), title);
    }

    write_fixture(
        &package,
        "context.json",
        json!({ "fixture": 1, "replies": { "context": { "frontmost": { "name": "Zed" } } }, "steps": [{ "query": "x" }] }),
    );
    let report = test(&package, false, &|| false).unwrap();
    assert_eq!(
        report.json["fixtures"][0]["diagnostic"]["field"],
        "replies.context.frontmost"
    );
}

#[test]
fn an_empty_clipboard_reply_reads_as_empty_and_a_missing_one_fails() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = capable(
        json!({ "clipboard": ["read"] }),
        "import { clipboard } from 'dupin';\n\
         export function search() {\n\
         \treturn [{ title: 'Paste', actions: [{ title: 'Paste', run: 'paste' }] }];\n\
         }\n\
         export const actions = {\n\
         \tasync paste() {\n\
         \t\ttry { return { type: 'toast', text: (await clipboard.readText()) ?? 'empty' }; }\n\
         \t\tcatch (error) { return { type: 'toast', text: error.code }; }\n\
         \t},\n\
         };\n",
    );
    for (replies, toast) in [
        (json!({ "clipboard": null }), "empty"),
        (
            json!({ "clipboard": { "type": "text", "text": "copied" } }),
            "copied",
        ),
        (json!({}), "unavailable"),
    ] {
        write_fixture(
            &package,
            "paste.json",
            json!({ "fixture": 1, "replies": replies, "steps": [{ "query": "x" }, { "activate": "Paste" }] }),
        );
        let report = test(&package, false, &|| false).unwrap();
        assert_eq!(
            steps(&report, 0)[1]["outcome"]["toasts"],
            json!([toast]),
            "{}",
            report.text
        );
    }
}

#[test]
fn cancelling_stops_the_running_step_and_every_fixture_after_it() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = capable(
        json!({}),
        "export function search() { return [{ title: 'Spin', actions: [{ title: 'Spin', run: 'spin' }] }]; }\n\
         export const actions = { spin() { for (;;) {} } };\n",
    );
    for name in ["a.json", "b.json"] {
        write_fixture(
            &package,
            name,
            json!({ "fixture": 1, "steps": [{ "query": "x" }, { "activate": "Spin" }] }),
        );
    }
    let started = Instant::now();
    let cancelled = || started.elapsed() > Duration::from_secs(1);
    let diagnostic = test(&package, false, &cancelled)
        .map(|report| report.text)
        .unwrap_err();
    assert_eq!(diagnostic.code, "cancelled");
    assert!(
        started.elapsed() < ACTION_DEADLINE / 2,
        "cancelling took {:?}",
        started.elapsed()
    );
}

#[test]
fn a_cancelled_headless_run_is_stopped() {
    let mut command = Command::new("/bin/sleep");
    command.arg("60");
    let started = Instant::now();
    let error = run_bounded(command, &|| started.elapsed() > Duration::from_millis(100)).unwrap_err();
    assert_eq!(error, "the headless run was cancelled");
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn a_linked_fixture_is_refused() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = scaffolded(dupin_ext_sdk::Template::JavaScript);
    let outside = tempfile::NamedTempFile::new().unwrap();
    fs::write(outside.path(), r#"{ "fixture": 1, "steps": [{ "query": "x" }] }"#).unwrap();
    std::os::unix::fs::symlink(outside.path(), package.join("fixtures/linked.json")).unwrap();
    match test(&package, false, &|| false) {
        Err(diagnostic) => assert_eq!(
            (diagnostic.code.as_ref(), diagnostic.file.as_deref()),
            ("invalid-fixture", Some("fixtures/linked.json"))
        ),
        Ok(report) => panic!("a linked fixture ran: {}", report.text),
    }
}

#[test]
fn render_scripts_type_each_query_and_move_to_each_selection() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = scaffolded(dupin_ext_sdk::Template::JavaScript);
    fs::write(
        package.join("src/main.js"),
        "export function search(query) { return [1, 2, 3].map((n) => ({ title: `${query} ${n}`, text: query || '-' })); }",
    )
    .unwrap();
    let extension = load_folder(&package).unwrap();
    let fixture = dupin_ext_sdk::fixture::parse(
        "fixtures/x.json",
        json!({
            "fixture": 1,
            "steps": [{ "query": "a" }, { "select": 2 }, { "activate": "Copy" }, { "query": "b c" }, { "select": 1 }, { "select": 0 }, { "query": "" }, { "query": "d" }],
        })
        .to_string()
        .as_bytes(),
    )
    .unwrap();
    let replayed = replay(&extension, "fixtures/x.json", &fixture, &|| false).unwrap();
    assert!(replayed.steps.iter().all(|step| step.problem.is_none()));
    let events = script_for(&replayed.steps, &[], QUICK).0["events"].clone();
    let kinds: Vec<String> = events
        .as_array()
        .unwrap()
        .iter()
        .map(|event| match event["type"].as_str().unwrap() {
            "type" => format!("type {}", event["text"].as_str().unwrap()),
            "key" if event["cmd"] == true => format!("cmd+{}", event["name"].as_str().unwrap()),
            "key" => event["name"].as_str().unwrap().to_owned(),
            other => other.to_owned(),
        })
        .collect();
    assert_eq!(
        kinds,
        [
            "type greeter a",
            "Down",
            "Down",
            "cmd+a",
            "Backspace",
            "type b c",
            "Down",
            "Up",
            "cmd+a",
            "Backspace",
            "type d",
            "mark"
        ]
    );
    let times: Vec<f64> = events
        .as_array()
        .unwrap()
        .iter()
        .map(|event| event["t"].as_f64().unwrap())
        .collect();
    assert!(times.is_sorted_by(|a, b| a < b), "{times:?}");
    assert_eq!(
        script_for(&replayed.steps[..1], &[], QUICK).0["events"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn a_query_matches_the_items_catalogue_as_the_launcher_does() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = capable(
        json!({ "clipboard": ["paste"] }),
        "export function items(ctx) {\n\
         \tconst rows = [\n\
         \t\t{ id: 'tea', title: 'Green tea', keywords: ['matcha'], actions: [{ title: 'Paste', paste: 'tea' }] },\n\
         \t\t{ id: 'coffee', title: 'Coffee', keywords: ['espresso'] },\n\
         \t];\n\
         \treturn ctx.reason === 'more'\n\
         \t\t? { type: 'update', append: [{ id: 'cocoa', title: 'Cocoa' }] }\n\
         \t\t: { items: rows, cursor: '2', more: true };\n\
         }\n",
    );
    write_fixture(
        &package,
        "items.json",
        json!({ "fixture": 1, "steps": [
            { "query": "" },
            { "query": "matcha" },
            { "activate": "paste" },
            { "query": "coco" },
        ] }),
    );
    let report = test(&package, false, &|| false).unwrap();
    let steps = steps(&report, 0);
    let titles = |step: usize| -> Vec<&str> {
        steps[step]["outcome"]["rows"]
            .as_array()
            .unwrap_or_else(|| panic!("{}", report.text))
            .iter()
            .map(|row| row["title"].as_str().unwrap())
            .collect()
    };
    assert_eq!(titles(0), ["Green tea", "Coffee", "Cocoa"]);
    assert_eq!(titles(1), ["Green tea"]);
    assert_eq!(steps[1]["outcome"]["rows"][0]["keywords"], json!(["matcha"]));
    assert_eq!(steps[2]["outcome"], json!({ "effect": { "paste": "tea" } }));
    assert_eq!(titles(3), ["Cocoa"]);
}

#[test]
fn a_paste_the_package_may_not_make_copies_instead_and_says_why() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let main = "export function search() { return [{ title: 'Tea', actions: [{ title: 'Paste', paste: 'tea' }, { title: 'Put back', run: 'put' }] }]; }\n\
                export const actions = { put: () => ({ type: 'paste' }) };\n";
    for (capabilities, consent, refused) in [
        (json!({}), json!({}), Some("undeclared")),
        (
            json!({ "clipboard": ["paste"] }),
            json!({ "clipboard:paste": "deny" }),
            Some("revoked"),
        ),
        (
            json!({ "clipboard": ["paste"] }),
            json!({ "clipboard:paste": "pending" }),
            Some("needs-consent"),
        ),
        (json!({ "clipboard": ["paste"] }), json!({}), None),
    ] {
        let (_root, package) = capable(capabilities, main);
        write_fixture(
            &package,
            "paste.json",
            json!({ "fixture": 1, "replies": { "consent": consent }, "steps": [{ "query": "tea" }, { "activate": "paste" }, { "activate": "Put back" }] }),
        );
        let report = test(&package, false, &|| false).unwrap();
        let steps = steps(&report, 0);
        let (row, returned) = (&steps[1]["outcome"], &steps[2]["outcome"]);
        match refused {
            Some(code) => {
                assert_eq!(row["effect"], json!({ "copy": "tea" }), "{}", report.text);
                assert_eq!(row["error"]["code"], code, "{}", report.text);
                assert_eq!(returned["panel"], "hide", "{}", report.text);
                assert_eq!(returned["error"]["code"], code, "{}", report.text);
            }
            None => {
                assert_eq!(row["effect"], json!({ "paste": "tea" }), "{}", report.text);
                assert_eq!(returned["panel"], "paste", "{}", report.text);
                assert!(returned["error"].is_null(), "{}", report.text);
            }
        }
    }
}

#[test]
fn kind_steps_run_a_declared_action_only_with_its_row_grant() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = capable(
        json!({ "rows": { "text": ["text"], "url": ["url"] } }),
        "export const search = (query) => [{ title: query }];\n\
         export const actions = { inspect: (data) => ({ type: 'toast', text: JSON.stringify(data) }) };\n",
    );
    let manifest = package.join("package.json");
    let mut json: Value = serde_json::from_str(&fs::read_to_string(&manifest).unwrap()).unwrap();
    json["dupin"]["provides"] = json!({ "kinds": {
        "text": { "inspect": { "field": "text" } },
        "url": { "inspect": { "field": "url" } },
    } });
    fs::write(&manifest, json.to_string()).unwrap();
    let run = |action: &str, input: Value, consent: &str| {
        write_fixture(
            &package,
            "kind.json",
            json!({
                "fixture": 1,
                "replies": { "consent": { "rows:text": consent, "rows:url": consent } },
                "steps": [{ "kind": { "action": action, "input": input } }, { "query": "next" }]
            }),
        );
        test(&package, false, &|| false).unwrap()
    };
    for input in [json!({ "text": "A" }), json!({ "url": "https://example.org" })] {
        let report = run("inspect", input.clone(), "allow");
        assert!(report.passed, "{}", report.text);
        assert_eq!(
            steps(&report, 0)[0]["outcome"]["toasts"],
            json!([input.to_string()])
        );
    }
    for input in [
        json!({ "url": "mailto:ada@example.com" }),
        json!({ "text": "A".repeat(5000) }),
    ] {
        let report = run("inspect", input, "allow");
        assert!(report.passed, "{}", report.text);
    }
    let long_url = format!("https://example.org/{}", "a".repeat(2048));
    for (action, input, consent, problem) in [
        (
            "other",
            json!({ "text": "A" }),
            "allow",
            "no declared text action",
        ),
        ("inspect", json!({ "text": "" }), "allow", "`kind.input.text`"),
        (
            "inspect",
            json!({ "text": "A".repeat(64 * 1024 + 1) }),
            "allow",
            "`kind.input.text`",
        ),
        (
            "inspect",
            json!({ "url": "file:///etc/hosts" }),
            "allow",
            "`kind.input.url`",
        ),
        ("inspect", json!({ "url": long_url }), "allow", "`kind.input.url`"),
        (
            "inspect",
            json!({ "url": "held://1" }),
            "allow",
            "`kind.input.url`",
        ),
        ("inspect", json!({ "text": "A" }), "deny", "rows:text"),
    ] {
        let report = run(action, input, consent);
        assert!(!report.passed, "{}", report.text);
        assert!(report.text.contains(problem), "{}", report.text);
        assert!(steps(&report, 0)[0]["problem"].is_string(), "{}", report.text);
        assert!(
            steps(&report, 0)[0]["outcome"]["toasts"].is_null(),
            "{}",
            report.text
        );
    }
}

#[test]
fn kind_steps_take_only_what_a_handoff_lets_an_action_do() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = capable(
        json!({ "rows": { "text": ["text"] }, "clipboard": ["paste"] }),
        "export const search = () => [{ title: 'Row', actions: [{ title: 'Open', push: { view: 'page', state: 1 } }] }];\n\
         export const views = { page: (ctx) => ({ type: 'list', items: [{ title: `state ${ctx.state}` }] }) };\n\
         export const actions = { act: (data, ctx) => data.text === 'context'\n\
           ? { type: 'toast', text: JSON.stringify([ctx.query, ctx.state]) }\n\
           : JSON.parse(data.text) };\n",
    );
    let manifest = package.join("package.json");
    let mut json: Value = serde_json::from_str(&fs::read_to_string(&manifest).unwrap()).unwrap();
    json["dupin"]["provides"] =
        json!({ "kinds": { "text": { "act": { "field": "text", "confirm": true } } } });
    fs::write(&manifest, json.to_string()).unwrap();
    let refused = [
        r#"{"type":"refresh","toast":"x"}"#,
        r#"{"type":"pop","toast":"x"}"#,
        r#"{"type":"replaceState","state":2,"toast":"x"}"#,
        r#"{"type":"push","view":"page","toast":"x"}"#,
        r#"{"type":"fieldErrors","errors":{"a":"b"}}"#,
        r#"{"type":"enter","command":"calendar"}"#,
    ]
    .map(|input| (input, None));
    let taken = [
        ("context", Some(("toasts", json!([r#"["",null]"#])))),
        (r#"{"type":"hide"}"#, Some(("panel", json!("hide")))),
        (r#"{"type":"paste"}"#, Some(("panel", json!("paste")))),
        (
            r#"{"type":"enter","command":"greeter","query":"q"}"#,
            Some((
                "panel",
                json!({ "enter": { "command": "greeter", "query": "q" } }),
            )),
        ),
    ];
    let cases: Vec<_> = refused.into_iter().chain(taken).collect();
    let kinds: Vec<Value> = cases
        .iter()
        .map(|(input, _)| json!({ "kind": { "action": "act", "input": { "text": input } } }))
        .collect();

    let mut on_a_page = vec![json!({ "query": "a" }), json!({ "activate": "Open" })];
    on_a_page.extend(kinds.clone());
    on_a_page.push(json!({ "back": true }));
    for (skipped, given) in [(2, on_a_page), (0, kinds)] {
        write_fixture(
            &package,
            "kind.json",
            json!({ "fixture": 1, "replies": { "consent": { "rows:text": "allow" } }, "steps": given }),
        );
        let report = test(&package, false, &|| false).unwrap();
        assert!(report.passed, "{}", report.text);
        for (step, (input, shown)) in steps(&report, 0)[skipped..].iter().zip(&cases) {
            let outcome = &step["outcome"];
            assert_eq!(
                outcome["effect"],
                json!({ "run": { "action": "act", "data": { "text": input } } })
            );
            assert!(
                outcome["rows"].is_null() && outcome["view"].is_null(),
                "{outcome}"
            );
            match shown {
                Some((key, value)) => {
                    assert_eq!(&outcome[*key], value, "{outcome}");
                    assert!(outcome["error"].is_null(), "{outcome}");
                }
                None => {
                    assert_eq!(outcome["error"]["code"], "invalid-effect", "{outcome}");
                    assert!(
                        outcome["toasts"].is_null() && outcome["panel"].is_null(),
                        "{outcome}"
                    );
                }
            }
        }
    }
}

#[test]
fn every_example_with_fixtures_passes_them() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/extensions");
    let mut tested = Vec::new();
    for entry in std::fs::read_dir(&examples).unwrap() {
        let package = entry.unwrap().path();
        if !package.join("fixtures").is_dir() {
            continue;
        }
        let report = test(&package, false, &|| false).unwrap();
        assert!(report.passed, "{}:\n{}", package.display(), report.text);
        tested.push(package.file_name().unwrap().to_string_lossy().into_owned());
    }
    tested.sort();
    assert_eq!(
        tested,
        [
            "audio",
            "bluetooth",
            "bookmarks",
            "browser-tabs",
            "ccusage",
            "change-case",
            "clipboard-queue",
            "colour",
            "date-time",
            "docker",
            "extension-manager",
            "github-work",
            "identifiers",
            "menu-search",
            "notes-js",
            "port",
            "proc",
            "reminders",
            "repo",
            "shortcuts",
            "ssh",
            "t3",
            "tailscale",
            "text-tools",
            "unicode",
            "url-router",
            "window-management",
            "window-switcher",
            "worktree",
        ]
    );
}

const ADVERSARY: &str = r#"
export const search = () => [{ title: 'Start', actions: [
    { title: 'Deeper', run: 'deeper' },
    { title: 'Bloat', run: 'bloat' },
    { title: 'Errors', run: 'errors' },
    { title: 'Shape', run: 'shape' },
] }];
export const views = {
    page: (ctx) => [{ title: `Page ${ctx.state.depth}`, actions: [
        { title: 'Deeper', run: 'deeper' },
        { title: 'Bloat', run: 'bloat' },
        { title: 'Replace', run: 'replace' },
    ] }],
};
export const actions = {
    deeper: (data, ctx) => ({ type: 'push', view: 'page', state: { depth: (ctx.state?.depth ?? 0) + 1 } }),
    bloat: () => ({ type: 'replaceState', state: 'x'.repeat(17 * 1024) }),
    errors: () => ({ type: 'fieldErrors', errors: { title: 'No' } }),
    shape: () => ({ type: 'push', view: 'page', state: { depth: 1 }, extra: true }),
    replace: (data, ctx) => ({ type: 'replaceState', state: { depth: ctx.state.depth * 10 }, toast: 'Replaced' }),
};
"#;

#[test]
fn deep_pushes_oversized_state_and_malformed_effects_are_refused() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let (_root, package) = capable(json!({}), ADVERSARY);
    let mut steps_json = vec![json!({ "query": "x" })];
    steps_json.extend((0..9).map(|_| json!({ "activate": "Deeper" })));
    steps_json.extend([
        json!({ "activate": "Replace" }),
        json!({ "activate": "Bloat" }),
        json!({ "back": true }),
    ]);
    write_fixture(
        &package,
        "deep.json",
        json!({ "fixture": 1, "steps": steps_json }),
    );
    write_fixture(
        &package,
        "root.json",
        json!({ "fixture": 1, "steps": [
            { "query": "x" },
            { "activate": "Errors" },
            { "activate": "Bloat" },
            { "activate": "Shape" },
            { "fill": { "title": "x" } },
        ] }),
    );
    write_fixture(
        &package,
        "back.json",
        json!({ "fixture": 1, "steps": [{ "query": "x" }, { "back": true }] }),
    );
    let report = test(&package, false, &|| false).unwrap();
    let names: Vec<&str> = report.json["fixtures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|fixture| fixture["file"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        ["fixtures/back.json", "fixtures/deep.json", "fixtures/root.json"]
    );

    let back = steps(&report, 0);
    assert_eq!(back[1]["problem"], "there is no page to close");

    let deep = steps(&report, 1);
    for (depth, step) in deep.iter().enumerate().take(9).skip(1) {
        assert_eq!(step["outcome"]["view"]["depth"], depth, "{}", report.text);
    }
    assert_eq!(
        deep[9]["outcome"]["error"]["code"], "too-deep",
        "a ninth view is refused: {}",
        report.text
    );
    assert_eq!(deep[10]["outcome"]["view"]["state"], json!({ "depth": 80 }));
    assert_eq!(deep[10]["outcome"]["toasts"], json!(["Replaced"]));
    assert_eq!(deep[11]["outcome"]["error"]["code"], "invalid-effect");
    assert_eq!(
        deep[11]["outcome"]["error"]["field"], "state",
        "an oversized state never reaches the page"
    );
    assert_eq!(deep[12]["outcome"]["view"]["depth"], 7);
    assert_eq!(deep[12]["outcome"]["view"]["state"], json!({ "depth": 7 }));

    let root = steps(&report, 2);
    assert_eq!(root[1]["outcome"]["error"]["code"], "invalid-effect");
    assert!(root[1]["outcome"]["view"].is_null(), "no form showed the errors");
    assert_eq!(root[2]["outcome"]["error"]["field"], "state");
    assert_eq!(root[3]["outcome"]["error"]["field"], "extra");
    assert_eq!(root[4]["problem"], "there is no form on screen to fill in");
}

#[test]
fn contacts_past_what_a_catalogue_holds_stay_listed_up_to_it_and_say_the_list_was_cut() {
    dupin_extension_host::skip_inside_a_sandbox!();
    let root = tempfile::tempdir().unwrap();
    let package = root.path().join("contacts");
    let shipped = crate::extensions::bundled::directory().unwrap().join("contacts");
    fs::create_dir_all(package.join("fixtures")).unwrap();
    for file in ["package.json", "main.ts"] {
        fs::copy(shipped.join(file), package.join(file)).unwrap();
    }
    for (blank, long, odd) in [
        (None, false, None),
        (Some(3), true, None),
        (None, false, Some(499)),
    ] {
        let cards: Vec<_> = (0..10_050)
            .map(|index| {
                let name = match (Some(index) == blank, long && index < 500) {
                    (true, _) => String::new(),
                    (false, true) => format!("Person {index:05} {}", "x".repeat(120)),
                    (false, false) => format!("Person {index:05}"),
                };
                let id = match Some(index) == odd {
                    true => "more-contacts:9".to_owned(),
                    false => format!("c{index}"),
                };
                json!({ "id": id, "name": name })
            })
            .collect();
        write_fixture(
            &package,
            "many.json",
            json!({
                "fixture": 1,
                "replies": { "contacts": cards },
                "steps": [
                    { "query": "Person 00000" },
                    { "query": "Person 09998" },
                    { "query": "Person 09999" },
                    { "query": "only the first" },
                ],
            }),
        );
        let report = test(&package, true, &|| false).unwrap();
        assert!(report.passed, "{}", report.text);
        let found: Vec<Vec<_>> = steps(&report, 0)
            .iter()
            .map(|step| {
                step["outcome"]["rows"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|row| {
                        row["title"]
                            .as_str()
                            .unwrap()
                            .chars()
                            .take(12)
                            .collect::<String>()
                    })
                    .collect()
            })
            .collect();
        assert_eq!(
            found,
            [
                vec!["Person 00000".to_owned()],
                vec!["Person 09998".to_owned()],
                if blank.is_some() {
                    vec!["Person 09999".to_owned()]
                } else {
                    vec![]
                },
                vec!["Only the fir".to_owned()],
            ],
            "{blank:?} {odd:?}"
        );
        let cut = &steps(&report, 0)[3]["outcome"]["rows"][0]["title"];
        assert_eq!(cut, "Only the first 9999 contacts are listed");
    }
}

#[test]
fn clipboard_queue_handles_overlapping_actions_and_refreshes_last_retention() {
    dupin_extension_host::skip_inside_a_sandbox!();
    use dupin_extension_host::{ActionEffect, HostRequest, PageContext, Services};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Mutex, mpsc};

    struct Gate {
        hit_tx: Mutex<Option<mpsc::Sender<()>>>,
        go_rx: Mutex<Option<mpsc::Receiver<()>>>,
    }

    struct Controller {
        hit_rx: mpsc::Receiver<()>,
        go_tx: Option<mpsc::Sender<()>>,
    }

    impl Controller {
        fn pair() -> (Arc<Gate>, Self) {
            let (hit_tx, hit_rx) = mpsc::channel();
            let (go_tx, go_rx) = mpsc::channel();
            (
                Arc::new(Gate {
                    hit_tx: Mutex::new(Some(hit_tx)),
                    go_rx: Mutex::new(Some(go_rx)),
                }),
                Self {
                    hit_rx,
                    go_tx: Some(go_tx),
                },
            )
        }

        fn wait_hit(&self) {
            self.hit_rx
                .recv_timeout(Duration::from_secs(10))
                .expect("worker did not reach intercepted operation");
        }

        fn release(&mut self) {
            if let Some(tx) = self.go_tx.take() {
                let _ = tx.send(());
            }
        }
    }

    impl Drop for Controller {
        fn drop(&mut self) {
            self.release();
        }
    }

    impl Gate {
        fn pause(&self) {
            if let Some(tx) = self.hit_tx.lock().unwrap().take() {
                let _ = tx.send(());
            }
            if let Some(rx) = self.go_rx.lock().unwrap().take() {
                let _ = rx.recv_timeout(Duration::from_secs(10));
            }
        }
    }

    struct Intercept {
        inner: Arc<dyn Services>,
        before: Box<dyn Fn(&str) + Send + Sync>,
    }

    impl Services for Intercept {
        fn active(&self) -> bool {
            self.inner.active()
        }

        fn opens(&self, url: &str) -> bool {
            self.inner.opens(url)
        }

        fn call(
            &self,
            request: HostRequest,
            op: &str,
            args: &[u8],
            deadline: Instant,
            cancelled: &AtomicBool,
        ) -> Vec<u8> {
            (self.before)(op);
            self.inner.call(request, op, args, deadline, cancelled)
        }

        fn ended(&self, run: u64, answered: &[u32]) {
            self.inner.ended(run, answered);
        }
    }

    let package = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/extensions/clipboard-queue");
    let extension = load_folder(&package).unwrap();
    let prefs = Arc::new(Preferences::default());
    let make_world = |replies: Value| {
        let parsed = dupin_ext_sdk::fixture::parse(
            "race.json",
            json!({ "fixture": 1, "replies": replies, "steps": [{ "query": "" }] })
                .to_string()
                .as_bytes(),
        )
        .unwrap();
        let now = dupin_ext_sdk::fixture::parse_time(&parsed.environment.now).unwrap();
        let world =
            services::Fixture::open(&extension, "race.json", &parsed.replies, &parsed.preferences, now)
                .unwrap();
        (parsed, world)
    };
    let make_host =
        |parsed: &Fixture| Host::replaying(Box::new(super::helper_command), Some(guest_environment(parsed)));
    let search_rows = |host: &Host, world: &services::Fixture| {
        host.search_with_preferences(
            &extension.compiled,
            "",
            10,
            &extension.preferences_with(&prefs),
            host.now() + QUERY_DEADLINE,
            &|| false,
            &world.bridge.call(&extension.package, Trigger::Query).services,
        )
        .unwrap()
    };
    let action_data = |rows: &[Row], row_title: &str, action_title: &str| -> Value {
        rows.iter()
            .find(|row| row.title == row_title)
            .and_then(|row| row.actions.iter().find(|action| action.title == action_title))
            .and_then(|action| match &action.effect {
                RowEffect::Run { data, .. } => data.clone(),
                _ => None,
            })
            .unwrap()
    };

    let (parsed, world) = make_world(json!({ "storage": ["first", "second"] }));
    let host = make_host(&parsed);
    let rows = search_rows(&host, &world);
    let paste_data = action_data(&rows, "Paste Next", "Paste Next");
    let clear_data = action_data(&rows, "Paste Next", "Clear Queue");
    let (gate, mut ctrl) = Controller::pair();
    let hit = Arc::new(AtomicBool::new(false));
    let intercept_services: Arc<dyn Services> = Arc::new(Intercept {
        inner: world
            .bridge
            .call(&extension.package, Trigger::Activation)
            .services,
        before: Box::new({
            let gate = gate.clone();
            let hit = hit.clone();
            move |op| {
                if op == "clipboard.write" && !hit.swap(true, Ordering::SeqCst) {
                    gate.pause();
                }
            }
        }),
    });
    let (clear_outcome, paste_outcome) = std::thread::scope(|scope| {
        let paste_thread = scope.spawn(|| {
            let paste_host = make_host(&parsed);
            paste_host
                .action(
                    &extension.compiled,
                    "paste",
                    &paste_data,
                    &PageContext::default(),
                    &extension.preferences_with(&prefs),
                    paste_host.now() + ACTION_DEADLINE,
                    &|| false,
                    &intercept_services,
                )
                .unwrap()
        });
        ctrl.wait_hit();
        let clear_outcome = host
            .action(
                &extension.compiled,
                "clear",
                &clear_data,
                &PageContext::default(),
                &extension.preferences_with(&prefs),
                host.now() + ACTION_DEADLINE,
                &|| false,
                &world
                    .bridge
                    .call(&extension.package, Trigger::Activation)
                    .services,
            )
            .unwrap();
        ctrl.release();
        (clear_outcome, paste_thread.join().unwrap())
    });
    assert_eq!(
        clear_outcome.effect.as_ref().and_then(ActionEffect::toast),
        Some("The queue changed. Choose again.")
    );
    assert!(matches!(paste_outcome.effect, Some(ActionEffect::Paste)));
    assert_eq!(world.take_effects().clipboard, vec!["first".to_owned()]);
    assert_eq!(
        world.storage_values(),
        vec![json!("second"), json!({ "text": "first", "last": true })]
    );

    let (parsed, world) =
        make_world(json!({ "storage": ["next-item", { "text": "old-last", "last": true }] }));
    let host = make_host(&parsed);
    let rows = search_rows(&host, &world);
    let paste_data = action_data(&rows, "Paste Next", "Paste Next");
    let retry_data = action_data(&rows, "Paste Last Again", "Paste Last Again");
    let (gate, mut ctrl) = Controller::pair();
    let hit = Arc::new(AtomicBool::new(false));
    let paste_services: Arc<dyn Services> = Arc::new(Intercept {
        inner: world
            .bridge
            .call(&extension.package, Trigger::Activation)
            .services,
        before: Box::new({
            let gate = gate.clone();
            let hit = hit.clone();
            move |op| {
                if op == "clipboard.write" && !hit.swap(true, Ordering::SeqCst) {
                    gate.pause();
                }
            }
        }),
    });
    let (retry_outcome, paste_outcome) = std::thread::scope(|scope| {
        let paste_thread = scope.spawn(|| {
            let paste_host = make_host(&parsed);
            paste_host
                .action(
                    &extension.compiled,
                    "paste",
                    &paste_data,
                    &PageContext::default(),
                    &extension.preferences_with(&prefs),
                    paste_host.now() + ACTION_DEADLINE,
                    &|| false,
                    &paste_services,
                )
                .unwrap()
        });
        ctrl.wait_hit();
        let retry_outcome = host
            .action(
                &extension.compiled,
                "retry",
                &retry_data,
                &PageContext::default(),
                &extension.preferences_with(&prefs),
                host.now() + ACTION_DEADLINE,
                &|| false,
                &world
                    .bridge
                    .call(&extension.package, Trigger::Activation)
                    .services,
            )
            .unwrap();
        ctrl.release();
        (retry_outcome, paste_thread.join().unwrap())
    });
    assert_eq!(
        retry_outcome.effect.as_ref().and_then(ActionEffect::toast),
        Some("The queue changed. Choose again.")
    );
    assert!(matches!(paste_outcome.effect, Some(ActionEffect::Paste)));
    assert_eq!(world.take_effects().clipboard, vec!["next-item".to_owned()]);
    assert_eq!(
        world.storage_values(),
        vec![json!({ "text": "next-item", "last": true })]
    );

    let (parsed, world) = make_world(json!({ "storage": ["first", "second"] }));
    let host = make_host(&parsed);
    let rows = search_rows(&host, &world);
    let paste_data = action_data(&rows, "Paste Next", "Paste Next");
    let discard_data = action_data(&rows, "Paste Next", "Discard Next");
    let (gate, mut ctrl) = Controller::pair();
    let hit = Arc::new(AtomicBool::new(false));
    let discard_race_services: Arc<dyn Services> = Arc::new(Intercept {
        inner: world
            .bridge
            .call(&extension.package, Trigger::Activation)
            .services,
        before: Box::new({
            let gate = gate.clone();
            let hit = hit.clone();
            move |op| {
                if op == "storage.delete" && !hit.swap(true, Ordering::SeqCst) {
                    gate.pause();
                }
            }
        }),
    });
    let (mid_rows, discard_outcome, paste_outcome) = std::thread::scope(|scope| {
        let paste_thread = scope.spawn(|| {
            let paste_host = make_host(&parsed);
            paste_host
                .action(
                    &extension.compiled,
                    "paste",
                    &paste_data,
                    &PageContext::default(),
                    &extension.preferences_with(&prefs),
                    paste_host.now() + ACTION_DEADLINE,
                    &|| false,
                    &discard_race_services,
                )
                .unwrap()
        });
        ctrl.wait_hit();
        let mid_rows = search_rows(&host, &world);
        let discard_outcome = host
            .action(
                &extension.compiled,
                "discard",
                &discard_data,
                &PageContext::default(),
                &extension.preferences_with(&prefs),
                host.now() + ACTION_DEADLINE,
                &|| false,
                &world
                    .bridge
                    .call(&extension.package, Trigger::Activation)
                    .services,
            )
            .unwrap();
        ctrl.release();
        (mid_rows, discard_outcome, paste_thread.join().unwrap())
    });
    assert!(!mid_rows.iter().any(|row| row.title == "Paste Last Again"));
    assert_eq!(
        discard_outcome.effect.as_ref().and_then(ActionEffect::toast),
        Some("The queue changed. Choose again.")
    );
    assert!(matches!(paste_outcome.effect, Some(ActionEffect::Paste)));
    assert_eq!(world.take_effects().clipboard, vec!["first".to_owned()]);
    assert_eq!(
        world.storage_values(),
        vec![json!("second"), json!({ "text": "first", "last": true })]
    );

    let fifteen: Vec<Value> = (0..15).map(|i| json!(format!("item-{i}"))).collect();
    let (parsed, world) = make_world(json!({
        "storage": fifteen,
        "clipboard": { "type": "text", "text": "sixteenth" }
    }));
    let (gate, mut ctrl) = Controller::pair();
    let hit = Arc::new(AtomicBool::new(false));
    let (first_toast, second_toast) = std::thread::scope(|scope| {
        let ext = &extension;
        let prefs_ref = &prefs;
        let parsed_ref = &parsed;
        let services_a: Arc<dyn Services> = Arc::new(Intercept {
            inner: world.bridge.call(&ext.package, Trigger::Activation).services,
            before: Box::new({
                let gate = gate.clone();
                let hit = hit.clone();
                move |op| {
                    if op == "storage.list" && !hit.swap(true, Ordering::SeqCst) {
                        gate.pause();
                    }
                }
            }),
        });
        let a = scope.spawn(move || {
            let add_host = make_host(parsed_ref);
            let outcome = add_host
                .action(
                    &ext.compiled,
                    "add",
                    &Value::Null,
                    &PageContext::default(),
                    &ext.preferences_with(prefs_ref),
                    add_host.now() + ACTION_DEADLINE,
                    &|| false,
                    &services_a,
                )
                .unwrap();
            outcome
                .effect
                .as_ref()
                .and_then(ActionEffect::toast)
                .unwrap()
                .to_owned()
        });
        ctrl.wait_hit();
        let b_host = make_host(parsed_ref);
        let b_outcome = b_host
            .action(
                &ext.compiled,
                "add",
                &Value::Null,
                &PageContext::default(),
                &ext.preferences_with(prefs_ref),
                b_host.now() + ACTION_DEADLINE,
                &|| false,
                &world.bridge.call(&ext.package, Trigger::Activation).services,
            )
            .unwrap();
        let b_toast = b_outcome
            .effect
            .as_ref()
            .and_then(ActionEffect::toast)
            .unwrap()
            .to_owned();
        ctrl.release();
        (a.join().unwrap(), b_toast)
    });
    let mut toasts = [first_toast, second_toast];
    toasts.sort();
    assert_eq!(toasts, ["Added to queue", "The queue changed. Choose again."]);
    assert_eq!(world.storage_values().len(), 16);

    let (parsed, world) = make_world(json!({ "storage": [{ "lock": true, "at": 0 }, "only"] }));
    let host = make_host(&parsed);
    let rows = search_rows(&host, &world);
    let only_paste = action_data(&rows, "Paste Next", "Paste Next");
    let acted = host
        .action(
            &extension.compiled,
            "paste",
            &only_paste,
            &PageContext::default(),
            &extension.preferences_with(&prefs),
            host.now() + ACTION_DEADLINE,
            &|| false,
            &world
                .bridge
                .call(&extension.package, Trigger::Activation)
                .services,
        )
        .unwrap();
    assert!(matches!(acted.effect, Some(ActionEffect::Paste)));
    assert_eq!(world.take_effects().clipboard, vec!["only".to_owned()]);
    assert_eq!(
        world.storage_values(),
        vec![json!({ "text": "only", "last": true })]
    );

    let (parsed, world) = make_world(json!({ "storage": ["first", "second"] }));
    let host = make_host(&parsed);
    let rows = search_rows(&host, &world);
    let first_paste = action_data(&rows, "Paste Next", "Paste Next");
    let acted = host
        .action(
            &extension.compiled,
            "paste",
            &first_paste,
            &PageContext::default(),
            &extension.preferences_with(&prefs),
            host.now() + ACTION_DEADLINE,
            &|| false,
            &world
                .bridge
                .call(&extension.package, Trigger::Activation)
                .services,
        )
        .unwrap();
    assert!(matches!(acted.effect, Some(ActionEffect::Paste)));
    world.advance_clock(23 * 60 * 60 * 1000);
    let rows = search_rows(&host, &world);
    let second_paste = action_data(&rows, "Paste Next", "Paste Next");
    let acted = host
        .action(
            &extension.compiled,
            "paste",
            &second_paste,
            &PageContext::default(),
            &extension.preferences_with(&prefs),
            host.now() + ACTION_DEADLINE,
            &|| false,
            &world
                .bridge
                .call(&extension.package, Trigger::Activation)
                .services,
        )
        .unwrap();
    assert!(matches!(acted.effect, Some(ActionEffect::Paste)));
    world.advance_clock(2 * 60 * 60 * 1000);
    let rows = search_rows(&host, &world);
    assert!(rows.iter().any(|row| row.title == "Paste Last Again"));
    assert_eq!(
        world.storage_values(),
        vec![json!({ "text": "second", "last": true })]
    );

    let (parsed, world) = make_world(json!({
        "storage": [
            "second",
            { "text": "recovered", "last": true, "source": "gone-head-id" }
        ]
    }));
    let host = make_host(&parsed);
    let rows = search_rows(&host, &world);
    let retry_recovered = action_data(&rows, "Paste Last Again", "Paste Last Again");
    let acted = host
        .action(
            &extension.compiled,
            "retry",
            &retry_recovered,
            &PageContext::default(),
            &extension.preferences_with(&prefs),
            host.now() + ACTION_DEADLINE,
            &|| false,
            &world
                .bridge
                .call(&extension.package, Trigger::Activation)
                .services,
        )
        .unwrap();
    assert!(matches!(acted.effect, Some(ActionEffect::Paste)));
    assert_eq!(world.take_effects().clipboard, vec!["recovered".to_owned()]);
    assert_eq!(
        world.storage_values(),
        vec![json!("second"), json!({ "text": "recovered", "last": true })]
    );

    struct FailThirdPut {
        inner: Arc<dyn Services>,
        puts: std::sync::atomic::AtomicUsize,
    }

    impl Services for FailThirdPut {
        fn active(&self) -> bool {
            self.inner.active()
        }

        fn opens(&self, url: &str) -> bool {
            self.inner.opens(url)
        }

        fn call(
            &self,
            request: HostRequest,
            op: &str,
            args: &[u8],
            deadline: Instant,
            cancelled: &AtomicBool,
        ) -> Vec<u8> {
            if op == "storage.put" && self.puts.fetch_add(1, Ordering::SeqCst) == 2 {
                return br#"{"error":{"code":"quota-exceeded","message":"simulated failure"}}"#.to_vec();
            }
            self.inner.call(request, op, args, deadline, cancelled)
        }

        fn ended(&self, run: u64, answered: &[u32]) {
            self.inner.ended(run, answered);
        }
    }

    let (parsed, world) = make_world(json!({ "storage": ["first", "second"] }));
    let host = make_host(&parsed);
    let rows = search_rows(&host, &world);
    let paste_data = action_data(&rows, "Paste Next", "Paste Next");
    let fail_services: Arc<dyn Services> = Arc::new(FailThirdPut {
        inner: world
            .bridge
            .call(&extension.package, Trigger::Activation)
            .services,
        puts: std::sync::atomic::AtomicUsize::new(0),
    });
    assert!(
        host.action(
            &extension.compiled,
            "paste",
            &paste_data,
            &PageContext::default(),
            &extension.preferences_with(&prefs),
            host.now() + ACTION_DEADLINE,
            &|| false,
            &fail_services,
        )
        .is_err()
    );
    let rows = search_rows(&host, &world);
    let retry_recovered = action_data(&rows, "Paste Last Again", "Paste Last Again");
    let acted = host
        .action(
            &extension.compiled,
            "retry",
            &retry_recovered,
            &PageContext::default(),
            &extension.preferences_with(&prefs),
            host.now() + ACTION_DEADLINE,
            &|| false,
            &world
                .bridge
                .call(&extension.package, Trigger::Activation)
                .services,
        )
        .unwrap();
    assert!(matches!(acted.effect, Some(ActionEffect::Paste)));
    assert_eq!(world.take_effects().clipboard, vec!["first".to_owned()]);
    assert_eq!(
        world.storage_values(),
        vec![json!("second"), json!({ "text": "first", "last": true })]
    );

    struct FailSecondDelete {
        inner: Arc<dyn Services>,
        deletes: std::sync::atomic::AtomicUsize,
    }

    impl Services for FailSecondDelete {
        fn active(&self) -> bool {
            self.inner.active()
        }

        fn opens(&self, url: &str) -> bool {
            self.inner.opens(url)
        }

        fn call(
            &self,
            request: HostRequest,
            op: &str,
            args: &[u8],
            deadline: Instant,
            cancelled: &AtomicBool,
        ) -> Vec<u8> {
            if op == "storage.delete" && self.deletes.fetch_add(1, Ordering::SeqCst) == 1 {
                return br#"{"error":{"code":"unavailable","message":"interrupted clear"}}"#.to_vec();
            }
            self.inner.call(request, op, args, deadline, cancelled)
        }

        fn ended(&self, run: u64, answered: &[u32]) {
            self.inner.ended(run, answered);
        }
    }

    let (parsed, world) = make_world(json!({ "storage": ["first", "second"] }));
    let host = make_host(&parsed);
    let rows = search_rows(&host, &world);
    let paste_data = action_data(&rows, "Paste Next", "Paste Next");
    let clear_data = action_data(&rows, "Paste Next", "Clear Queue");
    let fail_first_delete: Arc<dyn Services> = Arc::new(FailSecondDelete {
        inner: world
            .bridge
            .call(&extension.package, Trigger::Activation)
            .services,
        deletes: std::sync::atomic::AtomicUsize::new(1),
    });
    assert!(
        host.action(
            &extension.compiled,
            "paste",
            &paste_data,
            &PageContext::default(),
            &extension.preferences_with(&prefs),
            host.now() + ACTION_DEADLINE,
            &|| false,
            &fail_first_delete,
        )
        .is_err()
    );
    let interrupt_clear: Arc<dyn Services> = Arc::new(FailSecondDelete {
        inner: world
            .bridge
            .call(&extension.package, Trigger::Activation)
            .services,
        deletes: std::sync::atomic::AtomicUsize::new(0),
    });
    assert!(
        host.action(
            &extension.compiled,
            "clear",
            &clear_data,
            &PageContext::default(),
            &extension.preferences_with(&prefs),
            host.now() + ACTION_DEADLINE,
            &|| false,
            &interrupt_clear,
        )
        .is_err()
    );
    let rows = search_rows(&host, &world);
    assert!(!rows.iter().any(|row| row.title == "Paste Last Again"));

    let (parsed, world) = make_world(json!({ "storage": ["first"] }));
    let host = make_host(&parsed);
    let rows = search_rows(&host, &world);
    let paste_data = action_data(&rows, "Paste Next", "Paste Next");
    world.advance_clock(23 * 60 * 60 * 1000);
    let fail_delete_at_23h: Arc<dyn Services> = Arc::new(FailSecondDelete {
        inner: world
            .bridge
            .call(&extension.package, Trigger::Activation)
            .services,
        deletes: std::sync::atomic::AtomicUsize::new(1),
    });
    let mut env_23h = guest_environment(&parsed);
    env_23h.now += 23 * 60 * 60 * 1000;
    let host_23h = Host::replaying(Box::new(super::helper_command), Some(env_23h));
    assert!(
        host_23h
            .action(
                &extension.compiled,
                "paste",
                &paste_data,
                &PageContext::default(),
                &extension.preferences_with(&prefs),
                host_23h.now() + ACTION_DEADLINE,
                &|| false,
                &fail_delete_at_23h,
            )
            .is_err()
    );
    world.advance_clock(2 * 60 * 60 * 1000);
    let mut env_25h = guest_environment(&parsed);
    env_25h.now += 25 * 60 * 60 * 1000;
    let host_25h = Host::replaying(Box::new(super::helper_command), Some(env_25h));
    let rows = search_rows(&host_25h, &world);
    assert!(!rows.iter().any(|row| row.title == "Paste Last Again"));

    let (parsed, world) = make_world(json!({ "storage": ["first"] }));
    let host = make_host(&parsed);
    let rows = search_rows(&host, &world);
    let paste_data = action_data(&rows, "Paste Next", "Paste Next");
    world.advance_clock(23 * 60 * 60 * 1000);
    let fail_delete_mid: Arc<dyn Services> = Arc::new(FailSecondDelete {
        inner: world
            .bridge
            .call(&extension.package, Trigger::Activation)
            .services,
        deletes: std::sync::atomic::AtomicUsize::new(1),
    });
    let mut env_23h = guest_environment(&parsed);
    env_23h.now += 23 * 60 * 60 * 1000;
    let host_23h = Host::replaying(Box::new(super::helper_command), Some(env_23h));
    assert!(
        host_23h
            .action(
                &extension.compiled,
                "paste",
                &paste_data,
                &PageContext::default(),
                &extension.preferences_with(&prefs),
                host_23h.now() + ACTION_DEADLINE,
                &|| false,
                &fail_delete_mid,
            )
            .is_err()
    );
    world.advance_clock(60 * 60 * 1000 + 1);
    let mut env_boundary = guest_environment(&parsed);
    env_boundary.now += 24 * 60 * 60 * 1000;
    let host_boundary = Host::replaying(Box::new(super::helper_command), Some(env_boundary));
    let rows = search_rows(&host_boundary, &world);
    assert!(!rows.iter().any(|row| row.title == "Paste Last Again"));
}
