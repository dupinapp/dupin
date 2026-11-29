//! The Mac's paired Bluetooth devices, as IOBluetooth knows them, and macOS's Bluetooth access.
//!
//! Touching IOBluetooth while macOS hasn't been asked raises its prompt, so the backend is only
//! reached through the bluetooth service, which reads [`access`] first, and the prompt is only
//! raised by [`request_access`].

use std::cell::OnceCell;

use block2::RcBlock;
use dupin_host_services::OsAccess;
use dupin_host_services::bluetooth::{Address, Bluetooth, Device, Kind};
use objc2::MainThreadMarker;
use objc2::rc::{Retained, autoreleasepool};
use objc2_app_kit::NSApplication;
use objc2_core_bluetooth::{CBCentralManager, CBManager, CBManagerAuthorization};
use objc2_foundation::NSOperationQueue;
use objc2_io_bluetooth::{self as io, IOBluetoothDevice};

use crate::privacy::{Access, Permission};

pub(crate) const SETTINGS_URL: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Bluetooth";

/// macOS's answer for Bluetooth access, read without prompting.
pub(crate) fn access() -> Access {
    // SAFETY: The class property only reads the app's authorization; it never prompts.
    authorization(unsafe { CBManager::authorization_class() })
}

fn authorization(raw: CBManagerAuthorization) -> Access {
    match raw {
        CBManagerAuthorization::NotDetermined => Access::NotDetermined,
        CBManagerAuthorization::Restricted => Access::Restricted,
        CBManagerAuthorization::Denied => Access::Denied,
        CBManagerAuthorization::AllowedAlways => Access::Allowed,
        _ => Access::Unknown,
    }
}

/// Asks macOS for Bluetooth access, on a deliberate press, while it hasn't been asked. macOS
/// shows its prompt when the app first makes a Bluetooth manager; the answer is read again
/// when Settings or the panel regains focus.
pub fn request_access() {
    if access() != Access::NotDetermined {
        return;
    }
    // Without a usage description macOS ends the app rather than prompting.
    if crate::bundle::info_string("NSBluetoothAlwaysUsageDescription").is_none() {
        return;
    }
    let request = RcBlock::new(|| {
        let main = MainThreadMarker::new().expect("NSOperationQueue.mainQueue runs on the main thread");
        let app = NSApplication::sharedApplication(main);
        if !app.isActive() {
            app.activate();
        }
        thread_local! {
            static MANAGER: OnceCell<Retained<CBCentralManager>> = const { OnceCell::new() };
        }
        // SAFETY: A manager with no delegate only raises the prompt; it scans for nothing.
        MANAGER.with(|manager| {
            manager.get_or_init(|| unsafe { CBCentralManager::new() });
        });
    });
    // SAFETY: The block captures nothing.
    unsafe { NSOperationQueue::mainQueue().addOperationWithBlock(&request) };
}

/// The bluetooth service's backend: IOBluetooth's paired devices.
pub struct PairedDevices;

/// The paired devices IOBluetooth holds, each with its address in canonical form.
fn paired() -> Vec<(Retained<IOBluetoothDevice>, Address)> {
    // SAFETY: Listing the paired devices reads IOBluetooth's own records.
    let Some(paired) = (unsafe { IOBluetoothDevice::pairedDevices() }) else {
        return Vec::new();
    };
    paired
        .iter()
        .filter_map(|object| {
            let device = object.downcast::<IOBluetoothDevice>().ok()?;
            // SAFETY: Reading a paired device's address.
            let address = Address::parse(&unsafe { device.addressString() }?.to_string()).ok()?;
            Some((device, address))
        })
        .collect()
}

impl Bluetooth for PairedDevices {
    fn access(&self) -> OsAccess {
        Permission::Bluetooth.status().os_access()
    }

    fn paired(&self) -> Vec<Device> {
        autoreleasepool(|_| {
            paired()
                .into_iter()
                .map(|(device, address)| {
                    // SAFETY: Each reads what IOBluetooth holds of a paired device; none connects.
                    let (name, connected, major, minor) = unsafe {
                        (
                            device.nameOrAddress().map(|name| name.to_string()),
                            device.isConnected(),
                            device.deviceClassMajor(),
                            device.deviceClassMinor(),
                        )
                    };
                    // A device with no name reports its address in its own form instead.
                    let name = name
                        .filter(|name| Address::parse(name).ok().as_ref() != Some(&address))
                        .unwrap_or_default();
                    Device {
                        kind: kind(major, minor, &name),
                        name,
                        address,
                        connected,
                    }
                })
                .collect()
        })
    }

    fn set_connected(&self, address: &Address, connect: bool) {
        autoreleasepool(|_| {
            let Some((device, _)) = paired().into_iter().find(|(_, listed)| listed == address) else {
                return;
            };
            // SAFETY: Both are synchronous and return once the baseband connection is made or
            // closed, or the attempt failed; the service reads the outcome from the list again.
            unsafe {
                match (connect, device.isConnected()) {
                    (true, false) => {
                        device.openConnection();
                    }
                    (false, true) => {
                        device.closeConnection();
                    }
                    _ => {}
                }
            }
        });
    }
}

/// What a device is, from its class of device's major and minor numbers.
fn kind(major: u32, minor: u32, name: &str) -> Kind {
    match major {
        io::kBluetoothDeviceClassMajorComputer => Kind::Computer,
        io::kBluetoothDeviceClassMajorPhone => Kind::Phone,
        io::kBluetoothDeviceClassMajorAudio => match minor {
            io::kBluetoothDeviceClassMinorAudioHeadset | io::kBluetoothDeviceClassMinorAudioHeadphones => {
                Kind::Headphones
            }
            io::kBluetoothDeviceClassMinorAudioLoudspeaker => Kind::Speaker,
            _ => Kind::Audio,
        },
        io::kBluetoothDeviceClassMajorPeripheral => match (minor & 0x30, minor & 0x0F) {
            (
                _,
                io::kBluetoothDeviceClassMinorPeripheral2Joystick
                | io::kBluetoothDeviceClassMinorPeripheral2Gamepad,
            ) => Kind::Gamepad,
            (
                io::kBluetoothDeviceClassMinorPeripheral1Keyboard
                | io::kBluetoothDeviceClassMinorPeripheral1Combo,
                _,
            ) => Kind::Keyboard,
            (io::kBluetoothDeviceClassMinorPeripheral1Pointing, _)
                if name.to_lowercase().contains("trackpad") =>
            {
                Kind::Trackpad
            }
            (io::kBluetoothDeviceClassMinorPeripheral1Pointing, _) => Kind::Mouse,
            _ => Kind::Peripheral,
        },
        io::kBluetoothDeviceClassMajorWearable => Kind::Wearable,
        _ => Kind::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_device_class_names_its_kind() {
        for (major, minor, name, expected) in [
            (0x01, 0x03, "MacBook", Kind::Computer),
            (0x02, 0x03, "iPhone", Kind::Phone),
            (0x04, 0x06, "AirPods", Kind::Headphones),
            (0x04, 0x01, "Headset", Kind::Headphones),
            (0x04, 0x05, "Speaker", Kind::Speaker),
            (0x04, 0x08, "Car", Kind::Audio),
            (0x05, 0x10, "Magic Keyboard", Kind::Keyboard),
            (0x05, 0x30, "Keyboard with Touch ID", Kind::Keyboard),
            (0x05, 0x20, "Magic Mouse", Kind::Mouse),
            (0x05, 0x20, "Magic Trackpad", Kind::Trackpad),
            (0x05, 0x02, "Controller", Kind::Gamepad),
            (0x05, 0x01, "Joystick", Kind::Gamepad),
            (0x05, 0x05, "Pen", Kind::Peripheral),
            (0x07, 0x01, "Watch", Kind::Wearable),
            (0x06, 0x00, "Printer", Kind::Other),
            (0x1F, 0x00, "", Kind::Other),
        ] {
            assert_eq!(kind(major, minor, name), expected, "{name}");
        }
    }

    #[test]
    fn authorization_maps_to_access() {
        assert_eq!(
            authorization(CBManagerAuthorization::NotDetermined),
            Access::NotDetermined
        );
        assert_eq!(
            authorization(CBManagerAuthorization::Restricted),
            Access::Restricted
        );
        assert_eq!(authorization(CBManagerAuthorization::Denied), Access::Denied);
        assert_eq!(
            authorization(CBManagerAuthorization::AllowedAlways),
            Access::Allowed
        );
        assert_eq!(authorization(CBManagerAuthorization(9)), Access::Unknown);
    }
}
