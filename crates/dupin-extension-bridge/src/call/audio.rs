use dupin_host_services::audio::{Direction, MAX_ID_BYTES};
use dupin_host_services::effects::{Effect, Handler};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Nothing, bounded, decode};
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

pub(super) fn devices(host: &impl Handler<Devices>, args: &[u8]) -> Result<Value, Failure> {
    let Nothing {} = decode(args)?;
    host.handle(Devices)
}

pub(super) fn set_default(host: &impl Handler<Control>, args: &[u8]) -> Result<Value, Failure> {
    let DefaultArgs { direction, id } = decode(args)?;
    set(host, id, Setting::Default(direction))
}

pub(super) fn set_volume(host: &impl Handler<Control>, args: &[u8]) -> Result<Value, Failure> {
    let VolumeArgs { id, volume } = decode(args)?;
    set(host, id, Setting::Volume(volume))
}

pub(super) fn set_muted(host: &impl Handler<Control>, args: &[u8]) -> Result<Value, Failure> {
    let MutedArgs { id, muted } = decode(args)?;
    set(host, id, Setting::Muted(muted))
}

fn set(host: &impl Handler<Control>, id: String, setting: Setting) -> Result<Value, Failure> {
    bounded(&id, "id", MAX_ID_BYTES)?;
    Ok(json!({ "device": host.handle(Control { id, setting })? }))
}
