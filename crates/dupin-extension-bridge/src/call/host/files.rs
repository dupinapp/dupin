use dupin_broker::{FilesAccess, FilesKind, Request, Scope, ScopeKey};
use dupin_host_services::effects::Handler;
use dupin_host_services::files;
use serde_json::{Value, json};

use super::Host;
use crate::call::files::{List, Read, Root, Target};
use crate::services::Failure;

const DEFAULT_READ_BYTES: usize = 256 * 1024;
const MAX_READ_BYTES: usize = 2 * 1024 * 1024;

impl Handler<Read> for Host<'_> {
    fn handle(&self, Read(target): Read) -> Result<Value, Failure> {
        self.file_access(target, FilesAccess::Read)
    }
}

impl Handler<List> for Host<'_> {
    fn handle(&self, List(target): List) -> Result<Value, Failure> {
        self.file_access(target, FilesAccess::List)
    }
}

impl Host<'_> {
    fn file_access(&self, args: Target, access: FilesAccess) -> Result<Value, Failure> {
        let name = args.scope;
        let permit = self.session.permit(
            &Request::Files {
                scope: name.clone(),
                access,
                path: args.path.clone(),
            },
            self.asker,
        )?;
        let (Scope::Files { kind, .. }, Some(binding)) = (permit.scope(), permit.binding()) else {
            return Err(Failure::new(
                "failed",
                "the permit doesn't name a picked file or folder",
            ));
        };
        let kind = match kind {
            FilesKind::File => files::ScopeKind::File,
            FilesKind::Directory => files::ScopeKind::Directory,
        };
        let generation = permit.generation();
        let table = self.session.bridge.files(&self.session.package);
        let mut table = table.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let table = &mut *table;
        let private = &self.session.bridge.services.private_files;
        let fresh = || (generation, files::Files::excluding(private.clone()));
        let table = table.get_or_insert_with(fresh);
        if table.0 != generation {
            *table = fresh();
        }
        let table = &mut table.1;
        let picked = table
            .scopes()
            .find(|scope| scope.name() == name.as_str())
            .is_some_and(|scope| scope.kind() == kind);
        if !picked {
            private.check(binding).map_err(file_failure)?;
            let scope = files::Scope::pick(name.as_str(), kind, binding).map_err(file_failure)?;
            table.grant(scope);
        }
        let target = files::Target::Path {
            scope: name.as_str(),
            path: &args.path,
        };
        let value = match access {
            FilesAccess::Read => {
                let limit = args
                    .limit
                    .map_or(DEFAULT_READ_BYTES, |limit| (limit as usize).min(MAX_READ_BYTES));
                let contents = table.read(target, limit).map_err(file_failure)?;
                json!({
                    "text": String::from_utf8_lossy(&contents.bytes),
                    "size": contents.size,
                    "truncated": contents.truncated,
                    "handle": contents.handle.to_string(),
                })
            }
            FilesAccess::List => {
                let limit = args
                    .limit
                    .map_or(files::DEFAULT_LIST_ENTRIES, |limit| limit as usize);
                let listing = table.list(target, limit).map_err(file_failure)?;
                let entries: Vec<_> = listing
                    .entries
                    .iter()
                    .map(|entry| {
                        json!({
                            "name": entry.name,
                            "kind": match entry.kind {
                                files::EntryKind::File => "file",
                                files::EntryKind::Directory => "directory",
                                files::EntryKind::Symlink => "symlink",
                                files::EntryKind::Other => "other",
                            },
                            "size": entry.size,
                            "handle": entry.handle.map(|handle| handle.to_string()),
                        })
                    })
                    .collect();
                json!({ "entries": entries, "truncated": listing.truncated })
            }
        };
        self.session.release(&permit, self.asker)?;
        Ok(value)
    }
}

impl Handler<Root> for Host<'_> {
    fn handle(&self, Root(name): Root) -> Result<Value, Failure> {
        let key = ScopeKey::Files(name.clone());
        let access = self
            .session
            .bridge
            .lock()
            .broker
            .consents(&self.session.package)
            .into_iter()
            .find_map(|(scope, _)| match scope {
                Scope::Files { access, .. } if scope.key() == key => access.first().copied(),
                _ => None,
            })
            .unwrap_or(FilesAccess::Read);
        let permit = self.session.permit(
            &Request::Files {
                scope: name,
                access,
                path: String::new(),
            },
            self.asker,
        )?;
        let binding = permit
            .binding()
            .ok_or_else(|| Failure::new("failed", "the permit doesn't name a file or folder"))?;
        self.session
            .bridge
            .services
            .private_files
            .check(binding)
            .map_err(file_failure)?;
        let shown = self
            .session
            .bridge
            .shown_roots
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(binding)
            .cloned();
        let path = match shown {
            Some(shown) => shown,
            None => binding
                .to_str()
                .ok_or_else(|| Failure::new("failed", "the bound path isn't UTF-8"))?
                .to_owned(),
        };
        self.session.release(&permit, self.asker)?;
        Ok(json!({ "path": path }))
    }
}

fn file_failure(error: files::FileError) -> Failure {
    let code = match error {
        files::FileError::InvalidPath(_) | files::FileError::InvalidScopeName => "invalid",
        files::FileError::NotFound => "not-found",
        files::FileError::ScopeChanged => "scope-changed",
        _ => "failed",
    };
    Failure::new(code, error.to_string())
}
