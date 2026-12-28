#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(not(verus_keep_ghost), derive(Clone, Copy, Debug, PartialEq, Eq))]
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub enum SystemCommand {
    Sleep,
    LockScreen,
    SleepDisplays,
    Restart,
    ShutDown,
    LogOut,
    EmptyTrash,
    ToggleDarkMode,
}

impl SystemCommand {
    #[cfg_attr(verus_keep_ghost, verus_spec(allowed =>
        ensures
            allowed == (automation_enabled || self == Self::Sleep || self == Self::SleepDisplays
                || self == Self::LockScreen || self == Self::ToggleDarkMode),
    ))]
    pub fn is_available(self, automation_enabled: bool) -> bool {
        match self {
            Self::Restart | Self::ShutDown | Self::LogOut | Self::EmptyTrash => automation_enabled,
            Self::Sleep | Self::LockScreen | Self::SleepDisplays | Self::ToggleDarkMode => true,
        }
    }
}
