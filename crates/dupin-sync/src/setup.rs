use dupin_storage::{DeviceId, VaultKey};

use crate::error::{Error, Refusal, RotationRefusal};
use crate::folder::Folder;
use crate::keys::{LocalKeyStore, SharedKeyStore};
use crate::passphrase::Passphrase;
use crate::vault::{
    KdfParams, KeyMode, VaultHeader, current_header, new_vault_key, next_epoch_key, open_header, open_winner,
};

#[derive(Debug, Clone)]
pub struct Joined {
    pub key: VaultKey,
    pub header: VaultHeader,
}

pub fn create(
    folder: &Folder,
    device: DeviceId,
    passphrase: &Passphrase,
    kdf: KdfParams,
    local: &dyn LocalKeyStore,
    shared: Option<&dyn SharedKeyStore>,
) -> Result<Joined, Error> {
    if !passphrase.is_checked() {
        return Err(Error::KeyUnavailable);
    }
    if !folder.parsed_headers()?.is_empty() {
        return Err(Error::Refused(Refusal::HoldsAVault));
    }
    let key = new_vault_key()?;
    let mode = match shared {
        Some(_) => KeyMode::Keychain,
        None => KeyMode::Passphrase,
    };
    let header = VaultHeader::new(&key, mode, Some((passphrase, kdf)))?;
    local.store(key.id(), key.epoch(), key.key())?;
    if let Err(error) = folder.create_header(&header, device) {
        local.delete(key.id(), key.epoch())?;
        return Err(error);
    }
    if let Some(shared) = shared {
        shared.store(key.id(), key.epoch(), key.key())?;
    }
    Ok(Joined { key, header })
}

pub fn join(
    folder: &Folder,
    passphrase: Option<&Passphrase>,
    local: &dyn LocalKeyStore,
    shared: Option<&dyn SharedKeyStore>,
) -> Result<Joined, Error> {
    let headers = folder.parsed_headers()?;
    let (key, header) = open_winner(&headers, passphrase, shared)?;
    local.store(key.id(), key.epoch(), key.key())?;
    Ok(Joined { key, header })
}

pub fn resume(
    vault: [u8; 16],
    epoch: u32,
    folder: Option<&Folder>,
    local: &dyn LocalKeyStore,
) -> Result<Joined, Error> {
    let Some(folder) = folder else {
        return Err(Error::NoVault);
    };
    let headers = folder.parsed_headers()?;
    let mut candidates: Vec<&VaultHeader> = headers
        .iter()
        .filter(|header| header.id == vault && header.epoch >= epoch)
        .collect();
    candidates.sort_by(|a, b| match (a.outranks(b), b.outranks(a)) {
        (true, _) => std::cmp::Ordering::Less,
        (_, true) => std::cmp::Ordering::Greater,
        _ => std::cmp::Ordering::Equal,
    });
    for header in &candidates {
        if let Some(key) = local.load(vault, header.epoch)? {
            let key = VaultKey::new(vault, header.epoch, key)?;
            if header.verify(&key) {
                return Ok(Joined {
                    key,
                    header: (*header).clone(),
                });
            }
        }
    }
    match candidates.iter().any(|header| header.epoch > epoch) {
        true => Err(Error::NewerEpoch),
        false => Err(Error::NoVault),
    }
}

fn refuse_unless_current(headers: &[VaultHeader], current: &VaultKey) -> Result<VaultHeader, Error> {
    let refuse = |why| Err(Error::Rotation(why));
    let Some(winner) = headers.iter().map(|header| header.id).min() else {
        return Err(Error::NoVault);
    };
    if winner != current.id() {
        return refuse(RotationRefusal::LosingVault);
    }
    match current_header(headers, winner) {
        Some(top) if top.verify(current) => Ok(top.clone()),
        _ => refuse(RotationRefusal::NotCurrent),
    }
}

pub fn rotate(
    folder: &Folder,
    device: DeviceId,
    current: &VaultKey,
    passphrase: &Passphrase,
    kdf: KdfParams,
    local: &dyn LocalKeyStore,
    shared: Option<&dyn SharedKeyStore>,
) -> Result<Joined, Error> {
    if !passphrase.is_checked() {
        return Err(Error::Rotation(RotationRefusal::UncheckedPassphrase));
    }
    refuse_unless_current(&folder.parsed_headers()?, current)?;
    let key = match local.load(current.id(), current.epoch().saturating_add(1))? {
        Some(pending) => VaultKey::new(current.id(), current.epoch().saturating_add(1), pending)?,
        None => next_epoch_key(current)?,
    };
    if key.epoch() != current.epoch() + 1 {
        return Err(Error::Rotation(RotationRefusal::EpochsExhausted));
    }
    let mode = match shared {
        Some(_) => KeyMode::Keychain,
        None => KeyMode::Passphrase,
    };
    let header = VaultHeader::new(&key, mode, Some((passphrase, kdf)))?;
    local.store(key.id(), key.epoch(), key.key())?;
    if let Some(shared) = shared {
        shared.store(key.id(), key.epoch(), key.key())?;
    }
    let committed = refuse_unless_current(&folder.parsed_headers()?, current)
        .and_then(|_| folder.replace_header(&header, device));
    if let Err(error) = committed {
        if let Some(shared) = shared {
            shared.delete(key.id(), key.epoch())?;
        }
        return Err(error);
    }
    Ok(Joined { key, header })
}

pub fn adopt(
    folder: &Folder,
    passphrase: Option<&Passphrase>,
    current: &VaultKey,
    local: &dyn LocalKeyStore,
    shared: Option<&dyn SharedKeyStore>,
) -> Result<Joined, Error> {
    let headers = folder.parsed_headers()?;
    let refuse = |why| Err(Error::Rotation(why));
    if headers.iter().map(|header| header.id).min() != Some(current.id()) {
        return refuse(RotationRefusal::LosingVault);
    }
    let Some(top) = current_header(&headers, current.id()) else {
        return Err(Error::NoVault);
    };
    if top.epoch < current.epoch() || (top.epoch == current.epoch() && top.verify(current)) {
        return refuse(RotationRefusal::NothingNewer);
    }
    if top.epoch == current.epoch() {
        return refuse(RotationRefusal::SameEpochOtherKey);
    }
    let key = open_header(top, passphrase, shared)?;
    if let Some(leftover) = local.load(key.id(), key.epoch())?
        && leftover.as_bytes() != key.key().as_bytes()
    {
        local.delete(key.id(), key.epoch())?;
    }
    local.store(key.id(), key.epoch(), key.key())?;
    Ok(Joined {
        key,
        header: top.clone(),
    })
}
