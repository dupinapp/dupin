//! The Mac's paired Bluetooth devices, as IOBluetooth knows them, and macOS's Bluetooth access.
//!
//! Touching IOBluetooth while macOS hasn't been asked raises its prompt, so the backend is only
//! reached through the bluetooth service, which reads [`access`] first, and the prompt is only
//! raised by [`request_access`].
//!
//! IOBluetooth isn't thread-safe and needs a run loop, so every call into it runs on one
//! Bluetooth thread, one job at a time, while the host serves each request on a thread of its
//! own. The main thread can wait on an extension call, so it is never that thread.

use std::cell::{Cell, OnceCell};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::{OnceLock, mpsc};
use std::time::{Duration, Instant};

use block2::RcBlock;
use dupin_host_services::OsAccess;
use dupin_host_services::bluetooth::{Address, Bluetooth, Device, Kind};
use objc2::MainThreadMarker;
use objc2::rc::{Retained, autoreleasepool};
use objc2_app_kit::NSApplication;
use objc2_core_bluetooth::{CBCentralManager, CBManager, CBManagerAuthorization};
use objc2_core_foundation::{CFRetained, CFRunLoop, CFRunLoopTimer, kCFRunLoopDefaultMode};
use objc2_foundation::NSOperationQueue;
use objc2_io_bluetooth::{self as io, IOBluetoothDevice};

use crate::privacy::{Access, PermissionStatus};

pub(crate) const SETTINGS_URL: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Bluetooth";

/// IOKit's `kIOReturnSuccess`, which objc2-io-bluetooth doesn't export.
const K_IO_RETURN_SUCCESS: std::ffi::c_int = 0;
/// How long a connection may take to show as made or closed once IOBluetooth returns.
const SETTLE_TIMEOUT: Duration = Duration::from_secs(5);
const SETTLE_SLICE: Duration = Duration::from_millis(50);

/// macOS's answer for Bluetooth access, read without prompting.
pub(crate) fn access() -> Access {
    // SAFETY: The class property only reads the app's authorization; it never prompts.
    authorization(unsafe { CBManager::authorization_class() })
}

/// macOS's answer for Bluetooth access, or unavailable while macOS hasn't been asked and this
/// build can't ask.
pub fn status() -> PermissionStatus {
    match access() {
        Access::NotDetermined if !askable() => PermissionStatus::Unavailable,
        access => PermissionStatus::Access(access),
    }
}

/// Without a usage description macOS ends the app rather than prompting.
fn askable() -> bool {
    crate::bundle::info_string("NSBluetoothAlwaysUsageDescription").is_some()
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

/// Asks macOS for Bluetooth access, on a deliberate press, while it hasn't been asked, and
/// reports whether it asked. macOS shows its prompt when the app first makes a Bluetooth
/// manager; the answer is read again when Settings or the panel regains focus.
pub fn request_access() -> bool {
    if status() != PermissionStatus::Access(Access::NotDetermined) {
        return false;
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
    true
}

/// The bluetooth service's backend: IOBluetooth's paired devices.
pub struct PairedDevices;

type Job = Box<dyn FnOnce() + Send>;

struct BluetoothThread {
    jobs: mpsc::Sender<Job>,
    run_loop: RunLoop,
}

struct RunLoop(CFRetained<CFRunLoop>);

// SAFETY: Only CFRunLoopPerformBlock and CFRunLoopWakeUp reach the run loop from other threads,
// and both may be called from any thread.
unsafe impl Send for RunLoop {}
unsafe impl Sync for RunLoop {}

thread_local! {
    static QUEUE: OnceCell<mpsc::Receiver<Job>> = const { OnceCell::new() };
    static RUNNING: Cell<bool> = const { Cell::new(false) };
}

/// Runs `job` on the Bluetooth thread, started on first use, and waits for its answer.
fn on_bluetooth_thread<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static) -> T {
    static THREAD: OnceLock<BluetoothThread> = OnceLock::new();
    let thread = THREAD.get_or_init(|| {
        let (jobs, queue) = mpsc::channel();
        let (started, run_loop) = mpsc::sync_channel(0);
        std::thread::Builder::new()
            .name("bluetooth".into())
            .spawn(move || {
                QUEUE.with(|cell| cell.set(queue).ok());
                let current = CFRunLoop::current().expect("every thread has a run loop");
                // SAFETY: The callback does nothing, and a run loop with no timer or source
                // returns at once instead of waiting for work.
                let idle = unsafe {
                    CFRunLoopTimer::new(None, f64::MAX, 0.0, 0, 0, Some(never), std::ptr::null_mut())
                }
                .expect("a timer");
                // SAFETY: The default mode is a constant CoreFoundation defines.
                current.add_timer(Some(&idle), unsafe { kCFRunLoopDefaultMode });
                started
                    .send(RunLoop(current))
                    .expect("the first caller waits for the run loop");
                loop {
                    CFRunLoop::run();
                }
            })
            .expect("the Bluetooth thread starts");
        BluetoothThread {
            jobs,
            run_loop: run_loop.recv().expect("the Bluetooth thread sends its run loop"),
        }
    });
    let (reply, answer) = mpsc::sync_channel(1);
    thread
        .jobs
        .send(Box::new(move || {
            let _ = reply.send(catch_unwind(AssertUnwindSafe(job)));
        }))
        .expect("the Bluetooth thread runs for the app's life");
    let drain = RcBlock::new(drain);
    // SAFETY: The block captures nothing, and runs on the Bluetooth thread in its default mode.
    unsafe {
        thread
            .run_loop
            .0
            .perform_block(kCFRunLoopDefaultMode.map(|mode| &**mode), Some(&drain));
    }
    thread.run_loop.0.wake_up();
    match answer.recv().expect("the Bluetooth thread answers every job") {
        Ok(value) => value,
        Err(panic) => resume_unwind(panic),
    }
}

/// Runs the queued jobs in turn. A job that runs the run loop to wait lets this run again
/// inside it, which waits for that job to finish instead of starting another.
fn drain() {
    if RUNNING.replace(true) {
        return;
    }
    QUEUE.with(|queue| {
        let queue = queue.get().expect("only the Bluetooth thread drains");
        while let Ok(job) = queue.try_recv() {
            job();
        }
    });
    RUNNING.set(false);
}

unsafe extern "C-unwind" fn never(_: *mut CFRunLoopTimer, _: *mut std::ffi::c_void) {}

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
        status().os_access()
    }

    fn paired(&self) -> Vec<Device> {
        on_bluetooth_thread(|| autoreleasepool(|_| paired().into_iter().map(listed).collect()))
    }

    fn set_connected(&self, address: &Address, connect: bool) {
        let address = address.clone();
        on_bluetooth_thread(move || {
            autoreleasepool(|_| {
                let Some((device, _)) = paired().into_iter().find(|(_, listed)| listed == &address) else {
                    return;
                };
                // SAFETY: Both are synchronous and return once the baseband connection is made
                // or closed, or the attempt failed; the service reads the outcome from the list
                // again.
                unsafe {
                    match (connect, device.isConnected()) {
                        // A failed open, such as a page timeout, already took its full time;
                        // waiting for the link would only hold up every other request.
                        (true, false) => {
                            if device.openConnection() != K_IO_RETURN_SUCCESS {
                                return;
                            }
                        }
                        (false, true) => {
                            device.closeConnection();
                        }
                        _ => return,
                    }
                }
                settle(&device, connect);
            });
        });
    }
}

/// A paired device as the service lists it.
fn listed((device, address): (Retained<IOBluetoothDevice>, Address)) -> Device {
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
}

/// Waits, running the Bluetooth thread's run loop, until `device` shows as `connected`: it can
/// return from opening or closing the connection before it does.
fn settle(device: &IOBluetoothDevice, connected: bool) {
    let deadline = Instant::now() + SETTLE_TIMEOUT;
    // SAFETY: Reading whether the device is connected; the default mode is a constant
    // CoreFoundation defines.
    while unsafe { device.isConnected() } != connected && Instant::now() < deadline {
        CFRunLoop::run_in_mode(
            unsafe { kCFRunLoopDefaultMode },
            SETTLE_SLICE.as_secs_f64(),
            false,
        );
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
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn jobs_run_one_at_a_time_on_one_thread_even_while_one_waits_on_the_run_loop() {
        let running = Arc::new(AtomicUsize::new(0));
        let callers: Vec<_> = (0..4)
            .map(|_| {
                let running = running.clone();
                std::thread::spawn(move || {
                    on_bluetooth_thread(move || {
                        assert_eq!(
                            running.fetch_add(1, Ordering::SeqCst),
                            0,
                            "another job is running"
                        );
                        for _ in 0..3 {
                            // SAFETY: The default mode is a constant CoreFoundation defines.
                            CFRunLoop::run_in_mode(unsafe { kCFRunLoopDefaultMode }, 0.01, false);
                        }
                        running.fetch_sub(1, Ordering::SeqCst);
                        std::thread::current().id()
                    })
                })
            })
            .collect();
        let threads: Vec<_> = callers.into_iter().map(|caller| caller.join().unwrap()).collect();
        assert!(threads.iter().all(|thread| *thread == threads[0]));
        assert_ne!(threads[0], std::thread::current().id());
        let panicked = std::thread::spawn(|| on_bluetooth_thread(|| panic!("a failing job")))
            .join()
            .is_err();
        assert!(panicked, "a job's panic reaches its caller");
        assert_eq!(on_bluetooth_thread(|| 1), 1, "the thread outlives a failing job");
    }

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
