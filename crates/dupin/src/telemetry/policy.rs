#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub const SECONDS_PER_DAY: u64 = 86_400;

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[cfg_attr(not(verus_keep_ghost), derive(Clone, Copy, Debug, PartialEq, Eq))]
pub enum Off {
    Env(&'static str),
    Setting,
    Unofficial,
    Unsigned,
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[cfg_attr(not(verus_keep_ghost), derive(Debug, PartialEq, Eq))]
pub(crate) enum Plan {
    Notice,
    Save,
    Nothing,
    Send,
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures
        result.is_none() <==> (env.is_none() && enabled && endpoint && !unsigned),
        env.is_some() ==> result == Some(Off::Env(env.unwrap())),
        env.is_none() && !enabled ==> result == Some(Off::Setting),
        env.is_none() && enabled && !endpoint ==> result == Some(Off::Unofficial),
        env.is_none() && enabled && endpoint && unsigned ==> result == Some(Off::Unsigned),
))]
pub(crate) fn decide(
    env: Option<&'static str>,
    enabled: bool,
    endpoint: bool,
    unsigned: bool,
) -> Option<Off> {
    if let Some(name) = env {
        Some(Off::Env(name))
    } else if !enabled {
        Some(Off::Setting)
    } else if !endpoint {
        Some(Off::Unofficial)
    } else if unsigned {
        Some(Off::Unsigned)
    } else {
        None
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures
        (result == Plan::Notice) == (old(noticed_at).is_none() && !noticed_here),
        (result == Plan::Save) == (old(noticed_at).is_none() && noticed_here),
        (result == Plan::Send) == (old(noticed_at).is_some() && !noticed_here
            && (old(last_sent_day).is_none() || old(last_sent_day).unwrap() < now / 86_400)),
        *final(noticed_at) == if result == Plan::Save { Some(now) } else { *old(noticed_at) },
        *final(last_sent_day) == if result == Plan::Send { Some(now / 86_400) } else { *old(last_sent_day) },
))]
pub(crate) fn plan(
    noticed_at: &mut Option<u64>,
    last_sent_day: &mut Option<u64>,
    now: u64,
    noticed_here: bool,
) -> Plan {
    if noticed_at.is_none() {
        if noticed_here {
            *noticed_at = Some(now);
            Plan::Save
        } else {
            Plan::Notice
        }
    } else if noticed_here {
        Plan::Nothing
    } else {
        let today = now / SECONDS_PER_DAY;
        if matches!(*last_sent_day, Some(sent) if sent >= today) {
            Plan::Nothing
        } else {
            *last_sent_day = Some(today);
            Plan::Send
        }
    }
}

#[cfg(verus_keep_ghost)]
verus! {
    fn notice_before_send(notice: u64, first: u64, repeat: u64)
        requires repeat / 86_400 <= first / 86_400,
    {
        let mut seen = None;
        let mut sent = None;
        let prompt = plan(&mut seen, &mut sent, notice, false);
        assert(prompt == Plan::Notice);
        let saved = plan(&mut seen, &mut sent, notice, true);
        assert(saved == Plan::Save && sent.is_none());
        let quiet = plan(&mut seen, &mut sent, first, true);
        assert(quiet == Plan::Nothing);
        let ping = plan(&mut seen, &mut sent, first, false);
        assert(ping == Plan::Send);
        let repeated = plan(&mut seen, &mut sent, repeat, false);
        assert(repeated == Plan::Nothing && sent == Some(first / 86_400));
    }
}
