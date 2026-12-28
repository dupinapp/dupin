use dupin_host_services::effects::{Effect, Handler};
use dupin_host_services::windows::Frame;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Nothing, decode};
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

pub(super) fn read(host: &impl Handler<Read>, args: &[u8], read: Read) -> Result<Value, Failure> {
    let Nothing {} = decode(args)?;
    let field = match read {
        Read::Displays => "displays",
        Read::Focused => "window",
    };
    Ok(json!({ (field): host.handle(read)? }))
}

pub(super) fn set_frame(host: &impl Handler<SetFrame>, args: &[u8]) -> Result<Value, Failure> {
    let FrameArgs { x, y, width, height } = decode(args)?;
    let frame = host.handle(SetFrame(Frame::new(x, y, width, height)))?;
    Ok(json!({ "frame": frame }))
}
