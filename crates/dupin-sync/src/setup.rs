use dupin_storage::{DeviceId, VaultKey};

use crate::error::{Error, Refusal, RotationRefusal};
use crate::folder::Folder;
use crate::keys::{LocalKeyStore, SharedKeyStore};
use crate::passphrase::Passphrase;
use crate::vault::{
    HEADER_NAME, KdfParams, KeyMode, VaultHeader, current_header, new_vault_key, next_epoch_key, open_header,
    open_winner,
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
        shared.store_without_replacing(key.id(), key.epoch(), key.key())?;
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
    let Some(top) = current_header(&headers, vault).filter(|top| top.epoch >= epoch) else {
        return Err(Error::NoVault);
    };
    if let Some(key) = local.load(vault, top.epoch)? {
        let key = VaultKey::new(vault, top.epoch, key)?;
        if top.verify(&key) {
            return Ok(Joined {
                key,
                header: top.clone(),
            });
        }
    }
    match top.epoch > epoch {
        true => Err(Error::NewerEpoch),
        false => Err(Error::Rotation(RotationRefusal::SameEpochOtherKey)),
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

const CONFIRM_ATTEMPTS: usize = 3;

pub(crate) struct Rotation<'a> {
    folder: &'a Folder,
    device: DeviceId,
    current: &'a VaultKey,
    key: VaultKey,
    header: VaultHeader,
    local: &'a dyn LocalKeyStore,
    shared: Option<&'a dyn SharedKeyStore>,
}

impl<'a> Rotation<'a> {
    pub(crate) fn begin(
        folder: &'a Folder,
        device: DeviceId,
        current: &'a VaultKey,
        passphrase: &Passphrase,
        kdf: KdfParams,
        local: &'a dyn LocalKeyStore,
        shared: Option<&'a dyn SharedKeyStore>,
    ) -> Result<Self, Error> {
        if !passphrase.is_checked() {
            return Err(Error::Rotation(RotationRefusal::UncheckedPassphrase));
        }
        refuse_unless_current(&folder.parsed_headers()?, current)?;
        let epoch = current
            .epoch()
            .checked_add(1)
            .ok_or(Error::Rotation(RotationRefusal::EpochsExhausted))?;
        let key = match local.load(current.id(), epoch)? {
            Some(pending) => VaultKey::new(current.id(), epoch, pending)?,
            None => next_epoch_key(current)?,
        };
        let mode = match shared {
            Some(_) => KeyMode::Keychain,
            None => KeyMode::Passphrase,
        };
        let header = VaultHeader::new(&key, mode, Some((passphrase, kdf)))?;
        local.store(key.id(), key.epoch(), key.key())?;
        let rotation = Self {
            folder,
            device,
            current,
            key,
            header,
            local,
            shared,
        };
        if let Some(shared) = shared {
            match shared.store_without_replacing(rotation.key.id(), rotation.key.epoch(), rotation.key.key())
            {
                Ok(()) => {}
                Err(Error::KeyConflict) => {
                    let committed = folder
                        .parsed_headers()?
                        .iter()
                        .any(|header| header.id == current.id() && header.epoch >= rotation.key.epoch());
                    let refusal = match committed {
                        true => RotationRefusal::SameEpochOtherKey,
                        false => RotationRefusal::ClaimUnfinished,
                    };
                    return Err(rotation.abandon(true, Error::Rotation(refusal)));
                }
                Err(error) => return Err(error),
            }
        }
        Ok(rotation)
    }

    pub(crate) fn check(&self) -> Result<(), Error> {
        refuse_unless_current(&self.folder.parsed_headers()?, self.current).map(drop)
    }

    pub(crate) fn write(&self) -> Result<(), Error> {
        self.folder.replace_header(&self.header, self.device)
    }

    pub(crate) fn confirm(&self) -> Result<(), Error> {
        for _ in 0..CONFIRM_ATTEMPTS {
            let headers = self.folder.headers()?;
            let parsed: Vec<VaultHeader> = headers
                .iter()
                .filter_map(|(_, header)| header.as_ref().ok().cloned())
                .collect();
            match current_header(&parsed, self.key.id()) {
                Some(top) if top.verify(&self.key) => {
                    let canonical = headers.iter().any(|(name, header)| {
                        name == HEADER_NAME && header.as_ref().is_ok_and(|h| h.verify(&self.key))
                    });
                    if canonical {
                        return Ok(());
                    }
                    self.write()?;
                }
                Some(top) if top.epoch == self.key.epoch() => {
                    return Err(Error::Rotation(RotationRefusal::SameEpochOtherKey));
                }
                _ => return Err(Error::Rotation(RotationRefusal::NotCurrent)),
            }
        }
        Err(Error::Rotation(RotationRefusal::SameEpochOtherKey))
    }

    pub(crate) fn conclude(&self, outcome: Result<(), Error>) -> Result<(), Error> {
        let Err(error) = outcome else {
            return Ok(());
        };
        let refused = matches!(
            error,
            Error::Rotation(
                RotationRefusal::NotCurrent
                    | RotationRefusal::LosingVault
                    | RotationRefusal::SameEpochOtherKey
            )
        );
        Err(self.abandon(refused, error))
    }

    pub(crate) fn commit(&self) -> Result<(), Error> {
        self.conclude(
            self.check()
                .and_then(|()| self.write())
                .and_then(|()| self.confirm()),
        )
    }

    pub(crate) fn abandon(&self, forget_local: bool, why: Error) -> Error {
        match self.release(forget_local) {
            Ok(()) => why,
            Err(release) => Error::KeyStore(format!("{why}; the new key's item stays: {release}")),
        }
    }

    fn release(&self, forget_local: bool) -> Result<(), Error> {
        let shared = match self.shared {
            Some(shared) => shared.delete_matching(self.key.id(), self.key.epoch(), self.key.key()),
            None => Ok(()),
        };
        let local = match forget_local {
            true => self.local.delete(self.key.id(), self.key.epoch()),
            false => Ok(()),
        };
        shared.and(local)
    }

    pub(crate) fn joined(self) -> Joined {
        Joined {
            key: self.key,
            header: self.header,
        }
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
    let rotation = Rotation::begin(folder, device, current, passphrase, kdf, local, shared)?;
    rotation.commit()?;
    Ok(rotation.joined())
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
