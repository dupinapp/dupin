use std::collections::HashMap;
use std::io::Read;
use std::sync::Arc;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use dupin_broker::{Generation, PackageId};
use dupin_host_services::windows::{Catalogue, Choice, Target};
use serde_json::{Value, json};

use crate::Failure;

#[derive(Default)]
pub(crate) struct Choices {
    lists: HashMap<(PackageId, Catalogue), List>,
}

struct List {
    search: Arc<()>,
    generation: Generation,
    targets: HashMap<String, Choice>,
}

pub struct SelectedChoice<'a> {
    pub kind: Catalogue,
    pub id: &'a str,
    pub title: &'a str,
    pub subtitle: &'a str,
}

pub(crate) struct Selected {
    pub kind: Catalogue,
    pub id: String,
}

impl Choices {
    pub(crate) fn forget(&mut self, package: &PackageId) {
        self.lists.retain(|(id, _), _| id != package);
    }

    pub(crate) fn selected(
        &self,
        package: &PackageId,
        generation: Generation,
        row: &SelectedChoice<'_>,
    ) -> Option<Selected> {
        let list = self.lists.get(&(package.clone(), row.kind))?;
        let choice = list.targets.get(row.id)?;
        (list.generation == generation && choice.title == row.title && choice.subtitle == row.subtitle).then(
            || Selected {
                kind: row.kind,
                id: row.id.to_owned(),
            },
        )
    }

    pub(crate) fn begin(&mut self, package: &PackageId, generation: Generation, kind: Catalogue) -> Arc<()> {
        let search = Arc::new(());
        self.lists.insert(
            (package.clone(), kind),
            List {
                search: search.clone(),
                generation,
                targets: HashMap::new(),
            },
        );
        search
    }

    pub(crate) fn issue(
        &mut self,
        package: &PackageId,
        search: &Arc<()>,
        kind: Catalogue,
        choices: Vec<Choice>,
    ) -> Result<Value, Failure> {
        let list = self
            .lists
            .get_mut(&(package.clone(), kind))
            .filter(|list| Arc::ptr_eq(&list.search, search))
            .ok_or_else(|| Failure::new("cancelled", "The search ended."))?;
        let mut handles = vec![0; 24 * choices.len()];
        std::fs::File::open("/dev/urandom")
            .and_then(|mut file| file.read_exact(&mut handles))
            .map_err(|_| Failure::new("failed", "Could not create selection handles."))?;
        let mut targets = HashMap::new();
        let mut rows = Vec::new();
        for (handle, choice) in handles.as_chunks::<24>().0.iter().zip(choices) {
            let id = URL_SAFE_NO_PAD.encode(handle);
            rows.push(json!({"id": id, "title": choice.title, "subtitle": choice.subtitle}));
            targets.insert(id, choice);
        }
        list.targets = targets;
        Ok(Value::Array(rows))
    }

    pub(crate) fn take(
        &mut self,
        package: &PackageId,
        generation: Generation,
        kind: Catalogue,
        id: &str,
    ) -> Result<Box<dyn Target>, Failure> {
        let key = (package.clone(), kind);
        let target = self
            .lists
            .get_mut(&key)
            .filter(|list| list.generation == generation)
            .and_then(|list| list.targets.remove(id))
            .ok_or_else(|| Failure::new("not-found", "Search again to refresh the selection."))?;
        self.lists.remove(&key);
        Ok(target.target)
    }
}
