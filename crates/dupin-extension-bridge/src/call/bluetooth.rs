use std::time::Instant;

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
    pub(super) deadline: Instant,
}

impl Effect for SetConnected {
    type Output = Result<Value, Failure>;
}

pub(super) fn call(
    host: &(impl Handler<Devices> + Handler<SetConnected>),
    op: &Op<'_>,
) -> Result<Value, Failure> {
    match op.method {
        "devices" => {
            let Nothing {} = op.decode()?;
            Ok(json!({ "devices": host.handle(Devices)? }))
        }
        method @ ("connect" | "disconnect") => {
            let DeviceArgs { address } = op.decode()?;
            let change = SetConnected {
                address: Address::parse(&address)?,
                connect: method == "connect",
                deadline: op.deadline,
            };
            Ok(json!({ "outcome": host.handle(change)? }))
        }
        _ => Err(op.unknown()),
    }
}
