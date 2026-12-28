use dupin_host_services::bluetooth::Address;
use dupin_host_services::effects::{Effect, Handler};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Nothing, decode};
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

pub(super) fn devices(host: &impl Handler<Devices>, args: &[u8]) -> Result<Value, Failure> {
    let Nothing {} = decode(args)?;
    Ok(json!({ "devices": host.handle(Devices)? }))
}

pub(super) fn set_connected(
    host: &impl Handler<SetConnected>,
    args: &[u8],
    connect: bool,
) -> Result<Value, Failure> {
    let DeviceArgs { address } = decode(args)?;
    let change = SetConnected {
        address: Address::parse(&address)?,
        connect,
    };
    Ok(json!({ "outcome": host.handle(change)? }))
}
