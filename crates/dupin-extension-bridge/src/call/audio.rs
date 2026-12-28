use dupin_host_services::audio::{Direction, MAX_ID_BYTES};
use dupin_host_services::effects::{Effect, Handler};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Nothing, Op, bounded};
use crate::services::Failure;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DefaultArgs {
    direction: Direction,
    id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VolumeArgs {
    id: String,
    volume: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MutedArgs {
    id: String,
    muted: bool,
}

pub(super) struct Devices;

impl Effect for Devices {
    type Output = Result<Value, Failure>;
}

pub(super) enum Setting {
    Default(Direction),
    Volume(f64),
    Muted(bool),
}

pub(super) struct Control {
    pub(super) id: String,
    pub(super) setting: Setting,
}

impl Effect for Control {
    type Output = Result<Value, Failure>;
}

pub(super) fn devices(host: &impl Handler<Devices>, op: &Op<'_>) -> Result<Value, Failure> {
    let Nothing {} = op.decode()?;
    host.handle(Devices)
}

pub(super) fn control(host: &impl Handler<Control>, op: &Op<'_>) -> Result<Value, Failure> {
    let (id, setting) = match op.method {
        "setDefault" => {
            let DefaultArgs { direction, id } = op.decode()?;
            (id, Setting::Default(direction))
        }
        "setVolume" => {
            let VolumeArgs { id, volume } = op.decode()?;
            (id, Setting::Volume(volume))
        }
        "setMuted" => {
            let MutedArgs { id, muted } = op.decode()?;
            (id, Setting::Muted(muted))
        }
        _ => return Err(op.unknown()),
    };
    bounded(&id, "id", MAX_ID_BYTES)?;
    Ok(json!({ "device": host.handle(Control { id, setting })? }))
}
