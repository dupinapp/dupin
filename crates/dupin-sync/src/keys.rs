#[cfg(test)]
use std::collections::BTreeMap;
#[cfg(test)]
use std::sync::Mutex;

use dupin_storage::DataKey;

use crate::error::Error;
use crate::fsx::hex;

pub trait LocalKeyStore: Send + Sync {
    fn load(&self, vault: [u8; 16], epoch: u32) -> Result<Option<DataKey>, Error>;
    fn store(&self, vault: [u8; 16], epoch: u32, key: &DataKey) -> Result<(), Error>;
    fn delete(&self, vault: [u8; 16], epoch: u32) -> Result<(), Error>;
}

pub trait SharedKeyStore: Send + Sync {
    fn load(&self, vault: [u8; 16], epoch: u32) -> Result<Option<DataKey>, Error>;
    fn store_without_replacing(&self, vault: [u8; 16], epoch: u32, key: &DataKey) -> Result<(), Error>;
    fn delete_matching(&self, vault: [u8; 16], epoch: u32, key: &DataKey) -> Result<(), Error>;
}

pub fn account(vault: [u8; 16], epoch: u32) -> String {
    format!("vault-{}-{epoch}", hex(&vault))
}

#[cfg(test)]
#[derive(Default)]
pub(crate) struct MemoryKeys(Mutex<BTreeMap<String, DataKey>>);

#[cfg(test)]
impl MemoryKeys {
    fn map(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, DataKey>> {
        self.0.lock().unwrap_or_else(|poison| poison.into_inner())
    }

    fn put(&self, vault: [u8; 16], epoch: u32, key: &DataKey) -> Result<(), Error> {
        let mut map = self.map();
        match map.get(&account(vault, epoch)) {
            Some(stored) if stored.as_bytes() != key.as_bytes() => Err(Error::KeyConflict),
            Some(_) => Ok(()),
            None => {
                map.insert(account(vault, epoch), key.clone());
                Ok(())
            }
        }
    }
}

#[cfg(test)]
impl LocalKeyStore for MemoryKeys {
    fn load(&self, vault: [u8; 16], epoch: u32) -> Result<Option<DataKey>, Error> {
        Ok(self.map().get(&account(vault, epoch)).cloned())
    }

    fn store(&self, vault: [u8; 16], epoch: u32, key: &DataKey) -> Result<(), Error> {
        self.put(vault, epoch, key)
    }

    fn delete(&self, vault: [u8; 16], epoch: u32) -> Result<(), Error> {
        self.map().remove(&account(vault, epoch));
        Ok(())
    }
}

#[cfg(test)]
impl SharedKeyStore for MemoryKeys {
    fn load(&self, vault: [u8; 16], epoch: u32) -> Result<Option<DataKey>, Error> {
        LocalKeyStore::load(self, vault, epoch)
    }

    fn store_without_replacing(&self, vault: [u8; 16], epoch: u32, key: &DataKey) -> Result<(), Error> {
        self.put(vault, epoch, key)
    }

    fn delete_matching(&self, vault: [u8; 16], epoch: u32, key: &DataKey) -> Result<(), Error> {
        let mut map = self.map();
        let name = account(vault, epoch);
        if map
            .get(&name)
            .is_some_and(|stored| stored.as_bytes() == key.as_bytes())
        {
            map.remove(&name);
        }
        Ok(())
    }
}
