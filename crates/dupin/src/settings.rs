use std::path::{Path, PathBuf};

use dupin_core::Config;

mod document;
mod layers;
mod live;
pub mod overlay;
pub use layers::{LockedKeys, Paths, Table, load, read_layer, read_overlay, top_level};
pub use live::{Service, Update, check_locked};

pub fn path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("dupin").join(dupin_core::config::source::FILE_NAME))
}

pub fn writable(path: &Path) -> bool {
    let Ok(target) = resolve(path) else {
        return false;
    };
    if target.exists() && !can_write(&target) {
        return false;
    }
    target
        .ancestors()
        .skip(1)
        .find(|dir| dir.exists())
        .is_some_and(can_write)
}

fn can_write(path: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    std::ffi::CString::new(path.as_os_str().as_bytes())
        .is_ok_and(|c| unsafe { libc::access(c.as_ptr(), libc::W_OK) } == 0)
}

fn resolve(path: &Path) -> std::io::Result<PathBuf> {
    resolve_with(path, |_| {})
}

pub(super) fn resolve_with(path: &Path, mut visit: impl FnMut(&Path)) -> std::io::Result<PathBuf> {
    let mut path = path.to_owned();
    'links: for _ in 0..40 {
        visit(&path);
        let mut prefix = PathBuf::new();
        let mut components = path.components();
        while let Some(component) = components.next() {
            prefix.push(component.as_os_str());
            match std::fs::read_link(&prefix) {
                Ok(target) => {
                    visit(&prefix);
                    let target = match prefix.parent() {
                        Some(dir) => dir.join(target),
                        None => target,
                    };
                    path = if components.as_path().as_os_str().is_empty() {
                        target
                    } else {
                        target.join(components.as_path())
                    };
                    continue 'links;
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::NotFound | std::io::ErrorKind::InvalidInput
                    ) => {}
                Err(error) => return Err(error),
            }
        }
        return Ok(path);
    }
    Err(std::io::Error::other(format!(
        "{} has too many links",
        path.display()
    )))
}

fn read_source(path: &Path) -> std::io::Result<String> {
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;

    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "configuration must be a regular file",
        ));
    }
    let mut source = String::new();
    file.read_to_string(&mut source)?;
    Ok(source)
}

pub fn check(source: &str) -> Result<Config, String> {
    let problem = |error: dupin_core::config::source::SourceError| match error.offset() {
        Some(offset) => {
            let (line, column) = location(source, offset);
            format!("line {line}, column {column}: {error}")
        }
        None => error.to_string(),
    };
    let known = layers::known(source).map_err(problem)?;
    let config = known.config;
    validate(&config)?;
    match known.unknown {
        Some(unknown) => Err(problem(unknown)),
        None => Ok(config),
    }
}

fn validate(config: &Config) -> Result<(), String> {
    layers::check_values(config)?;
    crate::hotkey::parse(&config.hotkey).map_err(|_| format!("the hotkey {:?} is invalid", config.hotkey))?;
    crate::hotkey::parse(&config.selection_hotkey)
        .map_err(|_| format!("the selection hotkey {:?} is invalid", config.selection_hotkey))?;
    Ok(())
}

fn location(source: &str, offset: usize) -> (usize, usize) {
    let start = source.floor_char_boundary(offset);
    let prefix = &source[..start];
    let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
    let column = prefix
        .rsplit('\n')
        .next()
        .map_or(1, |line| line.chars().count() + 1);
    (line, column)
}

fn write(path: &Path, source: &str) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;

    if !writable(path) {
        return Err(std::io::Error::other(format!("{} is read-only", path.display())));
    }
    let target = resolve(path)?;
    let dir = target
        .parent()
        .ok_or_else(|| std::io::Error::other("no parent directory"))?;
    std::fs::create_dir_all(dir)?;
    let mut staged = tempfile::Builder::new()
        .prefix(&format!(".{}.", target.file_name().unwrap_or_default().display()))
        .suffix(".tmp")
        .tempfile_in(dir)?;
    match std::fs::symlink_metadata(&target) {
        Ok(old) => staged
            .as_file()
            .set_permissions(std::fs::Permissions::from_mode(old.permissions().mode() & 0o777))?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    staged.write_all(source.as_bytes())?;
    staged.persist(target).map(drop).map_err(|error| error.error)
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::{PermissionsExt, symlink};

    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dupin-settings-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn loads_config_with_a_missing_script_binding_at_startup() {
        let dir = scratch("missing-script");
        let path = dir.join("config.jsonc");
        let source = r#"{
  "file_limit": 37,
  "bindings": { "alt+cmd+t": { "target": "script", "script": "missing.sh" } }
}"#;
        std::fs::write(&path, source).unwrap();

        let (config, _, problem) = load(&Paths {
            base: Some(path),
            overlay: None,
        });
        assert_eq!(config, Config::parse(source).unwrap());
        assert_eq!(problem, None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_invalid_preferred_app_leaves_the_others_applied() {
        let dir = scratch("preferred-apps");
        let path = dir.join("config.jsonc");
        let source = r#"{ "preferred_apps": { "md": "org.example.Editor", "TXT": "org.example.Editor" } }"#;
        std::fs::write(&path, source).unwrap();

        let (config, _, problem) = load(&Paths {
            base: Some(path),
            overlay: None,
        });
        assert_eq!(config.preferred_apps.keys().collect::<Vec<_>>(), ["md"]);
        let problem = problem.unwrap();
        assert!(problem.contains("\"TXT\""), "{problem}");
        assert!(check(source).unwrap_err().contains("TXT"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_excluded_app_that_cant_match_leaves_the_others_excluded() {
        let dir = scratch("excluded-apps");
        let path = dir.join("config.jsonc");
        let source = r#"{ "history_excluded_apps": [
  "~/Applications/Mail.app", "/Applications/Notes.app", "Maps.app", "/Applications/Chess.app/"
] }"#;
        std::fs::write(&path, source).unwrap();

        let (config, _, problem) = load(&Paths {
            base: Some(path),
            overlay: None,
        });
        assert_eq!(config.history_excluded_apps, ["/Applications/Notes.app"]);
        let problem = problem.unwrap();
        assert!(problem.contains("\"~/Applications/Mail.app\""), "{problem}");
        assert!(check(source).unwrap_err().contains("Mail.app"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn migrates_toml_to_jsonc_and_removes_the_original() {
        let dir = scratch("toml-migration");
        let toml_path = dir.join("config.toml");
        let jsonc_path = dir.join("config.jsonc");
        std::fs::write(&toml_path, "file_limit = 37\nfuture_setting = true\n").unwrap();

        let (config, _, problem) = load(&Paths {
            base: Some(jsonc_path.clone()),
            overlay: None,
        });

        assert_eq!(config.file_limit, 37);
        assert!(problem.is_some());
        assert!(!toml_path.exists());
        let migrated = std::fs::read_to_string(&jsonc_path).unwrap();
        assert!(migrated.contains("\"$schema\": \"https://dupin.app/config.schema.json\""));
        assert!(migrated.contains("\"future_setting\": true"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn existing_jsonc_takes_precedence_over_toml_migration() {
        let dir = scratch("toml-migration-precedence");
        let toml_path = dir.join("config.toml");
        let jsonc_path = dir.join("config.jsonc");
        std::fs::write(&toml_path, "file_limit = 37\n").unwrap();
        std::fs::write(&jsonc_path, r#"{ "file_limit": 53 }"#).unwrap();

        let (config, _, problem) = load(&Paths {
            base: Some(jsonc_path.clone()),
            overlay: None,
        });

        assert_eq!(config.file_limit, 53);
        assert_eq!(problem, None);
        assert_eq!(
            std::fs::read_to_string(jsonc_path).unwrap(),
            r#"{ "file_limit": 53 }"#
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn failed_migration_check_keeps_toml_and_does_not_leave_jsonc() {
        let dir = scratch("toml-migration-check");
        let toml_path = dir.join("config.toml");
        let jsonc_path = dir.join("config.jsonc");
        std::fs::write(&toml_path, "up_key = \"ctrl+k\"\n").unwrap();

        let (_, _, problem) = load(&Paths {
            base: Some(jsonc_path.clone()),
            overlay: None,
        });

        assert!(problem.unwrap().contains("already shows a result's actions"));
        assert!(toml_path.exists());
        assert!(!jsonc_path.exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_list_key_the_panel_uses_is_invalid_and_never_launched_with() {
        let dir = scratch("taken-list-key");
        let path = dir.join("config.jsonc");
        let source = r#"{ "file_limit": 37, "up_key": "ctrl+k", "down_key": "ctrl+n" }"#;
        std::fs::write(&path, source).unwrap();
        let (config, _, problem) = load(&Paths {
            base: Some(path),
            overlay: None,
        });
        assert_eq!(config, Config::parse(r#"{ "file_limit": 37 }"#).unwrap());
        assert!(
            problem
                .unwrap()
                .starts_with("config.jsonc is invalid: `up_key`: ⌃K already shows a result's actions")
        );
        assert!(check(source).unwrap_err().contains("`up_key`"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_unknown_key_at_launch_is_reported_and_costs_only_itself() {
        let dir = scratch("unknown-key");
        let path = dir.join("config.jsonc");
        let source = "{ \"hotkey\": \"alt+space\",\n  \"future_setting\": true,\n  \"theme\": { \"corner_radius\": 28 } }\n";
        std::fs::write(&path, source).unwrap();
        let (config, _, problem) = load(&Paths {
            base: Some(path),
            overlay: None,
        });
        assert_eq!(
            config,
            Config::parse(r#"{ "hotkey": "alt+space", "theme": { "corner_radius": 28 } }"#).unwrap()
        );
        let problem = problem.unwrap();
        assert!(
            problem.starts_with("config.jsonc is invalid at line 2"),
            "{problem}"
        );
        assert!(
            check(source)
                .unwrap_err()
                .contains("unknown field `future_setting`")
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_composition_naming_what_dupin_lacks_is_invalid_where_it_is_read() {
        let dir = scratch("invalid-composition");
        let path = dir.join("config.jsonc");
        let source =
            r#"{ "file_limit": 37, "advanced": { "sources": { "apps": { "matcher": "builtin.prefx" } } } }"#;
        std::fs::write(&path, source).unwrap();
        let (config, _, problem) = load(&Paths {
            base: Some(path),
            overlay: None,
        });
        assert_eq!(config, Config::parse(r#"{ "file_limit": 37 }"#).unwrap());
        let problem = problem.unwrap();
        assert!(
            problem.starts_with(
                "config.jsonc is invalid: advanced.sources.apps: `builtin.prefx` isn't a matcher Dupin has"
            ),
            "{problem}"
        );
        assert!(
            check(source)
                .unwrap_err()
                .contains("`builtin.prefx` isn't a matcher")
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn hiding_an_action_the_kind_lacks_is_invalid_where_it_is_read() {
        let dir = scratch("invalid-hide");
        let path = dir.join("config.jsonc");
        let source = "{ \"file_limit\": 37,\n  \"advanced\": { \"kinds\": { \"file\": { \"hide\": [\"quicklook\"] } } } }\n";
        std::fs::write(&path, source).unwrap();
        let (config, _, problem) = load(&Paths {
            base: Some(path),
            overlay: None,
        });
        assert_eq!(config, Config::parse(r#"{ "file_limit": 37 }"#).unwrap());
        assert!(problem.unwrap().starts_with("config.jsonc is invalid at line 2"));
        let problem = check(source).unwrap_err();
        assert!(
            problem.contains(
                "advanced.kinds.file.hide names `quicklook`, which isn't one of the file kind's actions"
            ),
            "{problem}"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn reads_only_regular_files_including_through_links() {
        use std::os::unix::ffi::OsStrExt;

        let dir = scratch("regular-source");
        let real = dir.join("regular.jsonc");
        std::fs::write(&real, "{ \"file_limit\": 30 }\n").unwrap();
        let link = dir.join("config.jsonc");
        symlink(&real, &link).unwrap();
        assert_eq!(read_source(&link).unwrap(), "{ \"file_limit\": 30 }\n");
        assert!(read_source(&dir).is_err());
        let fifo = dir.join("pipe");
        let name = std::ffi::CString::new(fifo.as_os_str().as_bytes()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
        assert_eq!(
            read_source(&fifo).unwrap_err().kind(),
            std::io::ErrorKind::InvalidInput
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn check_locates_problems_and_rejects_unusable_hotkeys() {
        assert_eq!(check(r#"{ "file_limit": 30 }"#).unwrap().file_limit, 30);
        let problem = check("{\n  \"file_limit\": \"é\",,\n}\n").unwrap_err();
        assert!(problem.starts_with("line 2, column 21: "), "{problem}");
        let problem = check("{\n  \"future_key\": 1\n}\n").unwrap_err();
        assert!(
            problem.starts_with("line 2, column 3: unknown field"),
            "{problem}"
        );
        let problem = check("{\n  \"future_key\": 1,\n  \"file_limit\": \"many\"\n}\n").unwrap_err();
        assert!(problem.starts_with("line 3, column 17: "), "{problem}");
        let problem = check(r#"{ "future_key": 1, "hotkey": "Cmd+Nope" }"#).unwrap_err();
        assert!(problem.contains("hotkey"), "{problem}");
        assert!(
            check(r#"{ "hotkey": "Cmd+Nope" }"#)
                .unwrap_err()
                .contains("hotkey")
        );
        assert!(check(r#"{ "hotkey": "" }"#).is_ok());
        assert_eq!(location("é\nab", 4), (2, 2));
        assert_eq!(location("é", 1), (1, 1));
    }

    #[test]
    fn creates_a_missing_file() {
        let dir = scratch("missing");
        let path = dir.join("dupin/config.jsonc");
        write(&path, "{ \"a\": 1 }\n").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ \"a\": 1 }\n");
    }

    #[test]
    fn saving_config_preserves_custom_settings() {
        let config = dupin_core::Config::parse(
            r#"{ "dictionary_keywords": ["word", "lookup"], "display": "active" }"#,
        )
        .unwrap();
        let source = serde_json::to_string_pretty(&config).unwrap();
        let path = scratch("dictionary-keywords").join("config.jsonc");
        write(&path, &source).unwrap();

        let loaded = dupin_core::Config::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(loaded, config);
    }

    #[test]
    fn writes_through_a_symlink() {
        let dir = scratch("symlink");
        let real = dir.join("dotfiles.jsonc");
        std::fs::write(&real, "{ \"a\": 1 }\n").unwrap();
        let path = dir.join("config.jsonc");
        symlink(&real, &path).unwrap();

        write(&path, "{ \"a\": 2 }\n").unwrap();

        assert!(std::fs::symlink_metadata(&path).unwrap().is_symlink());
        assert_eq!(std::fs::read_to_string(&real).unwrap(), "{ \"a\": 2 }\n");
    }

    #[test]
    fn keeps_the_mode_of_the_file_it_replaces() {
        let dir = scratch("mode");
        let fresh = dir.join("fresh/config.jsonc");
        write(&fresh, "{ \"a\": 1 }\n").unwrap();
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&fresh), 0o600);

        let real = dir.join("dotfiles.jsonc");
        let path = dir.join("config.jsonc");
        std::fs::write(&real, "{ \"a\": 1 }\n").unwrap();
        symlink(&real, &path).unwrap();
        for kept in [0o600, 0o640, 0o644] {
            std::fs::set_permissions(&real, std::fs::Permissions::from_mode(kept)).unwrap();
            write(&path, "{ \"a\": 2 }\n").unwrap();
            assert_eq!(mode(&real), kept);
        }
    }

    #[test]
    fn never_writes_through_a_link_beside_the_target() {
        let dir = scratch("planted-link");
        let real = dir.join("dotfiles.jsonc");
        std::fs::write(&real, "{ \"a\": 1 }\n").unwrap();
        let path = dir.join("config.jsonc");
        symlink(&real, &path).unwrap();
        let victim = dir.join("victim");
        std::fs::write(&victim, "keep").unwrap();
        let planted = real.with_extension("jsonc.tmp");
        symlink(&victim, &planted).unwrap();

        write(&path, "{ \"a\": 2 }\n").unwrap();

        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "keep");
        assert!(std::fs::symlink_metadata(&planted).unwrap().is_symlink());
        assert!(std::fs::symlink_metadata(&real).unwrap().is_file());
        assert_eq!(std::fs::read_to_string(&real).unwrap(), "{ \"a\": 2 }\n");
    }

    #[test]
    fn leaves_a_read_only_file_alone() {
        let dir = scratch("read-only");
        let real = dir.join("store.jsonc");
        std::fs::write(&real, "{ \"a\": 1 }\n").unwrap();
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o444)).unwrap();
        let path = dir.join("config.jsonc");
        symlink(&real, &path).unwrap();

        assert!(!writable(&path));
        assert!(write(&path, "{ \"a\": 2 }\n").is_err());
        assert!(std::fs::symlink_metadata(&path).unwrap().is_symlink());
        assert_eq!(std::fs::read_to_string(&real).unwrap(), "{ \"a\": 1 }\n");
    }

    #[test]
    fn a_missing_file_is_writable() {
        assert!(writable(&scratch("absent").join("dupin/config.jsonc")));
    }

    #[test]
    fn creates_the_target_of_a_dangling_relative_symlink() {
        let dir = scratch("dangling");
        std::fs::create_dir(dir.join("dotfiles")).unwrap();
        let path = dir.join("config.jsonc");
        symlink("dotfiles/dupin.jsonc", &path).unwrap();

        write(&path, "{ \"a\": 1 }\n").unwrap();

        assert!(std::fs::symlink_metadata(&path).unwrap().is_symlink());
        assert_eq!(
            std::fs::read_to_string(dir.join("dotfiles/dupin.jsonc")).unwrap(),
            "{ \"a\": 1 }\n"
        );
    }

    #[test]
    fn a_writable_file_in_a_locked_directory_is_read_only() {
        let dir = scratch("locked-dir");
        let locked = dir.join("locked");
        std::fs::create_dir(&locked).unwrap();
        let path = locked.join("config.jsonc");
        std::fs::write(&path, "{ \"a\": 1 }\n").unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).unwrap();

        let result = writable(&path);
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(!result);
    }
}
