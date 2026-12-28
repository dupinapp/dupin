use dupin_host_services::bluetooth::Address;
use dupin_host_services::effects::{Effect, Handler};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Nothing, Op};
use crate::services::Failure;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeviceArgs {
    address: String,
}

pub(super) struct Devices;

impl Effect for Devices {
    type Output = Result<Value, Failure>;
}

pub(super) struct SetConnected {
    pub(super) address: Address,
    pub(super) connect: bool,
}

impl Effect for SetConnected {
    type Output = Result<Value, Failure>;
}

pub(super) fn devices(host: &impl Handler<Devices>, op: &Op<'_>) -> Result<Value, Failure> {
    let Nothing {} = op.decode()?;
    Ok(json!({ "devices": host.handle(Devices)? }))
}

pub(super) fn set_connected(
    host: &impl Handler<SetConnected>,
    op: &Op<'_>,
    connect: bool,
) -> Result<Value, Failure> {
    let DeviceArgs { address } = op.decode()?;
    let change = SetConnected {
        address: Address::parse(&address)?,
        connect,
    };
    Ok(json!({ "outcome": host.handle(change)? }))
}
