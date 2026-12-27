#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub struct Journal<T> {
    pub epoch: u64,
    pub revision: u64,
    pub entries: Vec<T>,
}

impl<T> Journal<T> {
    #[cfg_attr(verus_keep_ghost, verus_spec(
        ensures
            final(self).revision == old(self).revision.saturating_add(1),
            final(self).epoch == old(self).epoch,
            final(self).entries@ == if old(self).entries@.len() < 200 {
                old(self).entries@.push(id)
            } else {
                old(self).entries@.drop_first().push(id)
            },
            old(self).entries@.len() <= 200 ==> final(self).entries@.len() <= 200,
    ))]
    pub fn record(&mut self, id: T) {
        if self.entries.len() >= 200 {
            self.entries.remove(0);
        }
        self.entries.push(id);
        self.revision = self.revision.saturating_add(1);
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures
            result.is_some() == (epoch == self.epoch && since <= self.revision < u64::MAX
                && self.revision - since <= self.entries@.len()),
            result.is_some() ==> result.unwrap()@.len() == self.revision - since,
            result.is_some() ==> forall |i: int| 0 <= i < self.revision - since ==>
                #[trigger] result.unwrap()@[i] == self.entries@[self.entries@.len() - (self.revision - since) + i],
    ))]
    pub fn since(&self, epoch: u64, since: u64) -> Option<&[T]> {
        if epoch != self.epoch || since > self.revision || self.revision == u64::MAX {
            return None;
        }
        let count = self.revision - since;
        if count > self.entries.len() as u64 {
            return None;
        }
        Some(&self.entries[self.entries.len() - count as usize..])
    }
}

#[cfg(verus_keep_ghost)]
verus! {
    fn discarded_read_keeps_changes<T>(mut log: Journal<T>, since: u64, id: T)
        requires
            log.entries@.len() <= 200,
            since <= log.revision,
            log.revision - since <= log.entries@.len(),
            log.revision < u64::MAX,
    {
        let epoch = log.epoch;
        let first = log.since(epoch, since);
        assert(first.is_some());
        let ghost discarded = first.unwrap()@;
        log.record(id);
        let next = log.since(epoch, since);
        proof {
            if discarded.len() == 200 || log.revision == u64::MAX {
                assert(next.is_none());
            } else {
                assert(next.is_some());
                assert(next.unwrap()@ =~= discarded.push(id));
            }
        }
    }
}
