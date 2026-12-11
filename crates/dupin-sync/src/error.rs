use std::fmt;
use std::io;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    InsideDataDirectory,
    ContainsDataDirectory,
    NetworkFileSystem(String),
    Nfs,
    NotADirectory,
    HoldsAVault,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::InsideDataDirectory => f.write_str("the folder is inside Dupin's own data folder"),
            Refusal::ContainsDataDirectory => f.write_str("the folder contains Dupin's own data folder"),
            Refusal::NetworkFileSystem(kind) => write!(
                f,
                "the folder is on a {kind} network share, which can't replace files in one step"
            ),
            Refusal::Nfs => f.write_str("the folder is on NFS; turn on the NFS override to use it anyway"),
            Refusal::NotADirectory => f.write_str("the path is not a folder"),
            Refusal::HoldsAVault => f.write_str("the folder already holds a sync vault; join it instead"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RotationRefusal {
    NotCurrent,
    NothingNewer,
    LosingVault,
    UncheckedPassphrase,
    EpochsExhausted,
    SameEpochOtherKey,
    ClaimUnfinished,
}

impl fmt::Display for RotationRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            RotationRefusal::NotCurrent => {
                "this Mac doesn't hold the vault's current key; enter the new passphrase first (join again)"
            }
            RotationRefusal::NothingNewer => "the vault key hasn't been rotated on another Mac",
            RotationRefusal::LosingVault => "another vault in the folder wins; join it instead",
            RotationRefusal::UncheckedPassphrase => "the new passphrase needs to be a checked one",
            RotationRefusal::EpochsExhausted => "the vault has no key epochs left",
            RotationRefusal::SameEpochOtherKey => {
                "another Mac rotated to the same key epoch first; turn sync off here and join again"
            }
            RotationRefusal::ClaimUnfinished => {
                "another Mac started rotating the vault key and hasn't finished; choose Rotate Vault Key on that Mac again to finish it (see Sync in the documentation if that Mac is gone)"
            }
        })
    }
}

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Storage(dupin_storage::Error),
    Refused(Refusal),
    NoVault,
    BadHeader(String),
    UnacceptableKdf(String),
    WrongPassphrase,
    KeyUnavailable,
    NewerFormat,
    KeyStore(String),
    KeyConflict,
    Rotation(RotationRefusal),
    NewerEpoch,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(error) => write!(f, "sync folder I/O failed: {error}"),
            Error::Storage(error) => write!(f, "{error}"),
            Error::Refused(why) => write!(f, "can't sync to this folder: {why}"),
            Error::NoVault => f.write_str("the folder holds no sync vault yet"),
            Error::BadHeader(why) => write!(f, "the vault header is damaged or tampered with: {why}"),
            Error::UnacceptableKdf(why) => write!(f, "the vault header's key derivation is refused: {why}"),
            Error::WrongPassphrase => f.write_str("the passphrase doesn't open this vault"),
            Error::KeyUnavailable => f.write_str("the vault key isn't available on this Mac yet"),
            Error::NewerFormat => f.write_str("the sync folder was written by a newer version of Dupin"),
            Error::KeyStore(why) => write!(f, "couldn't use the vault key store: {why}"),
            Error::KeyConflict => f.write_str("a different key is already stored for this vault key epoch"),
            Error::Rotation(why) => write!(f, "{why}"),
            Error::NewerEpoch => {
                f.write_str("the vault key was rotated on another Mac; enter its new passphrase")
            }
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Error::Io(error)
    }
}

impl From<dupin_storage::Error> for Error {
    fn from(error: dupin_storage::Error) -> Self {
        Error::Storage(error)
    }
}
