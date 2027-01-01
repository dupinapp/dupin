mod files;
#[cfg(target_os = "linux")]
mod panel;
mod search;

use std::io::{self, Write};
use std::process::ExitCode;

use dupin_core::{Action, Intent};
use search::Search;

const HELP: &str = "dupin-linux — Experimental GTK4 launcher for Linux. Only macOS is officially supported.

Usage: dupin-linux [--help | --version | --smoke | --search QUERY | open --query QUERY | pick]

  --smoke         Check fixture searches without a display (also on macOS)
  --search QUERY  Print matching IDs and titles without opening anything
  open --query    Show the panel with an initial query
  pick            Choose a line from stdin and print it to stdout

Type ? for keywords, Space or file followed by Space for files or ~/ to browse. Ctrl+K shows actions.";

fn smoke() -> Result<(), String> {
    let mut search = Search::apps([
        ("calendar.desktop".into(), "Calendar".into()),
        ("calc.desktop".into(), "Calculator".into()),
        ("notes.desktop".into(), "日本語メモ".into()),
    ])?;
    assert_eq!(search.session.items().len(), 3);
    search.edit("no such app");
    search.intent(Intent::Down);
    assert_eq!(search.activate(false), None);
    search.edit("cal");
    assert_eq!(search.session.items().len(), 2);
    assert_eq!(search.activate(false), Some(Action::Open("calc.desktop".into())));
    search.intent(Intent::Up);
    assert_eq!(
        search.activate(false),
        Some(Action::Open("calendar.desktop".into()))
    );
    assert_eq!(search.session.selected(), 1);
    search.intent(Intent::Down);
    assert_eq!(search.session.selected(), 0);
    search.edit("日本");
    assert_eq!(search.activate(false), Some(Action::Open("notes.desktop".into())));
    search.edit("?");
    assert!(
        search
            .session
            .items()
            .iter()
            .any(|item| matches!(item.action("keyword"), Some(Action::Keyword(key)) if key == "file"))
    );
    search.edit("help source");
    assert_eq!(
        search.activate(false),
        Some(Action::OpenUrl("https://github.com/dupinapp/dupin".into()))
    );
    search.edit("");
    search.intent(Intent::Backspace);
    search.edit("gh 日本 &");
    search.intent(Intent::Actions);
    assert_eq!(search.action, Some(0));
    assert_eq!(
        search.activate(false),
        Some(Action::OpenUrl(
            "https://github.com/search?q=%E6%97%A5%E6%9C%AC%20%26".into()
        ))
    );
    let mut pick = Search::picker("one\n/never/open\ngh two\n")?;
    pick.edit("gh ");
    assert_eq!(pick.activate(false), Some(Action::Copy("gh two".into())));
    search.edit("");
    search.intent(Intent::Backspace);
    search.edit("/");
    assert!(search.busy());
    assert_eq!(search.activate(false), None);
    search.wait()?;
    search.intent(Intent::Backspace);
    assert!(!search.busy());
    assert_eq!(search.session.items().len(), 3);
    Ok(())
}

fn output(text: &str) -> Result<(), String> {
    match writeln!(io::stdout().lock(), "{text}") {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}

fn run(args: &[&str]) -> Result<ExitCode, String> {
    match args {
        ["-h" | "--help"] => output(HELP)?,
        ["-V" | "--version"] => output(concat!(
            "dupin-linux ",
            env!("CARGO_PKG_VERSION"),
            " (Experimental)"
        ))?,
        ["--smoke"] => {
            smoke()?;
            output("Applications, selection, keywords, web, folders and picker passed")?;
        }
        #[cfg(target_os = "linux")]
        [] => return panel::run("", false),
        #[cfg(target_os = "linux")]
        ["open", "--query", query] => return panel::run(query, false),
        #[cfg(target_os = "linux")]
        ["pick"] => return panel::run("", true),
        #[cfg(target_os = "linux")]
        ["--search", query] => panel::print_matches(query)?,
        #[cfg(not(target_os = "linux"))]
        [] | ["open", "--query", _] | ["pick"] | ["--search", _] => {
            return Err("This command requires Linux".into());
        }
        _ => {
            eprintln!("{HELP}");
            return Ok(ExitCode::from(2));
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    let Ok(args) = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string())
        .collect::<Result<Vec<_>, _>>()
    else {
        eprintln!("dupin-linux requires UTF-8 arguments");
        return ExitCode::from(2);
    };
    match run(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        Ok(status) => status,
        Err(error) => {
            eprintln!("dupin-linux: {error}");
            ExitCode::FAILURE
        }
    }
}
