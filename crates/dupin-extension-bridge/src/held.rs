//! Links the host holds for packages. A host service that may let a package offer a link it
//! must not read, such as the one that joins a calendar event's call with its passcode, hands
//! the guest a held link instead: `held://` and a number. A row of the call it was handed to may
//! offer it as an `open` action, and only choosing that action, which the app resolves here,
//! opens the link itself.

use std::collections::{BTreeMap, HashMap};

use dupin_broker::{Generation, PackageId};
use dupin_extension_host::held_link;

/// The most links held at once; the oldest give way, and a row still offering one says it is
/// gone until the package is searched again.
const MAX_HELD: usize = 1024;

#[derive(Default)]
pub(crate) struct Held {
    last: u64,
    /// Each held link's number, by the package it was held for and the link, so a link a
    /// package is handed again keeps its number.
    numbers: HashMap<(PackageId, String), u64>,
    /// The links by number, oldest first.
    links: BTreeMap<u64, Entry>,
}

struct Entry {
    package: PackageId,
    url: String,
    /// The package's generation when the link was last handed over. Anything that takes
    /// authority away moves the generation on, and the link with it.
    generation: Generation,
}

impl Held {
    /// The held link that stands for `url` to `package`.
    pub(crate) fn hold(&mut self, package: &PackageId, generation: Generation, url: String) -> String {
        let key = (package.clone(), url);
        if let Some(&number) = self.numbers.get(&key)
            && let Some(entry) = self.links.get_mut(&number)
        {
            entry.generation = generation;
            return held_link(number);
        }
        while self.links.len() >= MAX_HELD {
            let Some((_, oldest)) = self.links.pop_first() else {
                break;
            };
            self.numbers.remove(&(oldest.package, oldest.url));
        }
        self.last += 1;
        let (package, url) = key;
        self.numbers.insert((package.clone(), url.clone()), self.last);
        self.links.insert(
            self.last,
            Entry {
                package,
                url,
                generation,
            },
        );
        held_link(self.last)
    }

    /// What `link` opens, when it was held for `package` at `generation`.
    pub(crate) fn resolve(&self, package: &PackageId, generation: Generation, link: &str) -> Option<&str> {
        let number: u64 = link.strip_prefix("held://")?.parse().ok()?;
        self.links
            .get(&number)
            .filter(|entry| entry.package == *package && entry.generation == generation)
            .map(|entry| entry.url.as_str())
    }
}
