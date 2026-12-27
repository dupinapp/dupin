use dupin_host_services::effects::{Effect, Handler};
use dupin_host_services::windows::Frame;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Nothing, Op};
use crate::services::Failure;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FrameArgs {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

pub(super) enum Read {
    Displays,
    Focused,
}

impl Effect for Read {
    type Output = Result<Value, Failure>;
}

pub(super) struct SetFrame(pub(super) Frame);

impl Effect for SetFrame {
    type Output = Result<Value, Failure>;
}

pub(super) fn read(host: &impl Handler<Read>, op: &Op<'_>) -> Result<Value, Failure> {
    match op.method {
        "displays" => {
            let Nothing {} = op.decode()?;
            Ok(json!({ "displays": host.handle(Read::Displays)? }))
        }
        "focused" => {
            let Nothing {} = op.decode()?;
            Ok(json!({ "window": host.handle(Read::Focused)? }))
        }
        _ => Err(op.unknown()),
    }
}

pub(super) fn set_frame(host: &impl Handler<SetFrame>, op: &Op<'_>) -> Result<Value, Failure> {
    let FrameArgs { x, y, width, height } = op.decode()?;
    let frame = host.handle(SetFrame(Frame::new(x, y, width, height)))?;
    Ok(json!({ "frame": frame }))
}
