use std::cell::Cell;
use std::time::Instant;

use dupin_broker::{BluetoothAccess, Request};
use dupin_host_services::Authority;
use dupin_host_services::bluetooth::Address;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Nothing, Op};
use crate::Session;
use crate::services::Failure;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeviceArgs {
    address: String,
}

impl Session {
    pub(super) fn bluetooth(&self, op: &Op<'_>) -> Result<Value, Failure> {
        let bluetooth = &self.bridge.services.bluetooth;
        match op.method {
            "devices" => {
                let Nothing {} = op.decode()?;
                let permit = self.permit(&Request::Bluetooth(BluetoothAccess::Read), op.asker)?;
                let devices = bluetooth.devices()?;
                self.release(&permit, op.asker)?;
                Ok(json!({ "devices": devices }))
            }
            method @ ("connect" | "disconnect") => {
                let DeviceArgs { address } = op.decode()?;
                let address = Address::parse(&address)?;
                let permit = self.permit(&Request::Bluetooth(BluetoothAccess::Connect), op.asker)?;
                let timed_out = Cell::new(false);
                let outcome = self.effect(&permit, op.asker, |authority| {
                    let check = || {
                        if Instant::now() >= op.deadline {
                            timed_out.set(true);
                            Err(dupin_host_services::ServiceError::Withdrawn)
                        } else {
                            authority.check()
                        }
                    };
                    bluetooth.set_connected(&address, method == "connect", Authority::new(&check))
                });
                if timed_out.get() {
                    return Err(Failure::new(
                        "timeout",
                        "the call has no time left to connect or disconnect",
                    ));
                }
                let outcome = outcome?;
                Ok(json!({ "outcome": outcome }))
            }
            _ => Err(op.unknown()),
        }
    }
}
