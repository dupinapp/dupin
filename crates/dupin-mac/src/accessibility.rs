use std::ffi::c_void;
use std::ptr::{self, NonNull};
use std::sync::Once;

use objc2::rc::autoreleasepool;
use objc2_core_foundation::{
    CFArray, CFBoolean, CFDictionary, CFGetTypeID, CFRetained, CFString, CFType, CFTypeID,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString, NSUserDefaults};

const AX_ILLEGAL_ARGUMENT: i32 = -25201;
pub(crate) const AX_NO_VALUE: i32 = -25212;
pub(crate) const AX_POINT: u32 = 1;
pub(crate) const AX_SIZE: u32 = 2;
const AX_ERROR: u32 = 5;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> u8;
    fn AXIsProcessTrustedWithOptions(options: *const CFDictionary<CFString, CFBoolean>) -> u8;
    static kAXTrustedCheckOptionPrompt: *const CFString;
    fn AXUIElementGetTypeID() -> CFTypeID;
    fn AXUIElementCreateApplication(pid: i32) -> *mut CFType;
    fn AXUIElementCreateSystemWide() -> *mut CFType;
    fn AXUIElementSetMessagingTimeout(element: &CFType, timeout: f32) -> i32;
    fn AXUIElementCopyAttributeValue(element: &CFType, attribute: &CFString, value: &mut *mut CFType) -> i32;
    fn AXUIElementCopyMultipleAttributeValues(
        element: &CFType,
        attributes: &CFArray<CFString>,
        options: u32,
        values: &mut *mut CFArray<CFType>,
    ) -> i32;
    fn AXValueGetTypeID() -> CFTypeID;
    fn AXValueGetValue(value: &CFType, kind: u32, out: *mut c_void) -> u8;
}

pub const SETTINGS_URL: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";

pub fn is_trusted() -> bool {
    // SAFETY: A status query with no arguments.
    unsafe { AXIsProcessTrusted() != 0 }
}

const REQUESTED_KEY: &str = "RequestedAccessibility";

pub(crate) fn was_requested() -> bool {
    NSUserDefaults::standardUserDefaults().boolForKey(&NSString::from_str(REQUESTED_KEY))
}

pub fn request_once() -> bool {
    static REQUEST: Once = Once::new();
    let mut requested = false;
    REQUEST.call_once(|| {
        autoreleasepool(|_| {
            let defaults = NSUserDefaults::standardUserDefaults();
            let key = NSString::from_str(REQUESTED_KEY);
            if defaults.boolForKey(&key) {
                return;
            }
            defaults.setBool_forKey(true, &key);
            // SAFETY: The options dictionary outlives the call.
            unsafe {
                let options =
                    CFDictionary::from_slices(&[&*kAXTrustedCheckOptionPrompt], &[CFBoolean::new(true)]);
                AXIsProcessTrustedWithOptions(&*options);
            }
            requested = true;
        });
    });
    requested
}

pub(crate) fn application(pid: i32) -> Option<CFRetained<CFType>> {
    // SAFETY: Create returns an owned AXUIElement reference for this PID.
    Some(unsafe { CFRetained::from_raw(NonNull::new(AXUIElementCreateApplication(pid))?) })
}

pub(crate) struct SystemWide(CFRetained<CFType>);

const PROCESS_DEFAULT_TIMEOUT: f32 = 0.0;

pub(crate) fn system_wide() -> Option<SystemWide> {
    // SAFETY: Create returns an owned AXUIElement reference.
    Some(SystemWide(unsafe {
        CFRetained::from_raw(NonNull::new(AXUIElementCreateSystemWide())?)
    }))
}

impl SystemWide {
    pub(crate) fn focused_element(&self, timeout_seconds: f32) -> Option<CFRetained<CFType>> {
        if !set_timeout(&self.0, timeout_seconds) {
            return None;
        }
        let focused = attribute(&self.0, "AXFocusedUIElement");
        set_timeout(&self.0, PROCESS_DEFAULT_TIMEOUT);
        focused.ok()
    }
}

fn is_element(element: &CFType) -> bool {
    // SAFETY: The type ID query takes no arguments.
    CFGetTypeID(Some(element)) == unsafe { AXUIElementGetTypeID() }
}

pub(crate) fn set_timeout(element: &CFType, seconds: f32) -> bool {
    // SAFETY: The type check establishes that this is an AXUIElement.
    is_element(element) && unsafe { AXUIElementSetMessagingTimeout(element, seconds) == 0 }
}

pub(crate) fn attribute(element: &CFType, name: &str) -> Result<CFRetained<CFType>, i32> {
    if !is_element(element) {
        return Err(AX_ILLEGAL_ARGUMENT);
    }
    let mut value = ptr::null_mut();
    // SAFETY: The element was checked above, and Copy returns an owned CF reference.
    unsafe {
        let status = AXUIElementCopyAttributeValue(element, &CFString::from_str(name), &mut value);
        if status != 0 {
            return Err(status);
        }
        Ok(CFRetained::from_raw(NonNull::new(value).ok_or(AX_NO_VALUE)?))
    }
}

pub(crate) fn attributes<const N: usize>(
    element: &CFType,
    names: [&str; N],
) -> Option<[Result<CFRetained<CFType>, i32>; N]> {
    if !is_element(element) {
        return None;
    }
    let names = names.map(CFString::from_str);
    let names = CFArray::from_objects(&names.each_ref().map(|name| &**name));
    let mut values = ptr::null_mut();
    // SAFETY: The element was checked above, and Copy returns an owned array with a value per name.
    let values = unsafe {
        if AXUIElementCopyMultipleAttributeValues(element, &names, 0, &mut values) != 0 {
            return None;
        }
        CFRetained::from_raw(NonNull::new(values)?)
    };
    Some(std::array::from_fn(|index| {
        let value = values.get(index).ok_or(AX_NO_VALUE)?;
        match error_value(&value) {
            Some(error) => Err(error),
            None => Ok(value),
        }
    }))
}

fn error_value(value: &CFType) -> Option<i32> {
    let mut error = 0;
    // SAFETY: AXValueGetValue checks the kind and writes an AXError, which is an i32.
    unsafe {
        (CFGetTypeID(Some(value)) == AXValueGetTypeID()
            && AXValueGetValue(value, AX_ERROR, ptr::from_mut(&mut error).cast()) != 0)
            .then_some(error)
    }
}

pub(crate) fn read_frame(position: &CFType, size: &CFType) -> Option<NSRect> {
    // SAFETY: Check both CF types before passing them to AXValueGetValue.
    let value_type = unsafe { AXValueGetTypeID() };
    if CFGetTypeID(Some(position)) != value_type || CFGetTypeID(Some(size)) != value_type {
        return None;
    }
    let mut origin = NSPoint::ZERO;
    let mut dimensions = NSSize::ZERO;
    // SAFETY: AXValueGetValue checks the requested kind and writes only its corresponding type.
    unsafe {
        (AXValueGetValue(position, AX_POINT, ptr::from_mut(&mut origin).cast()) != 0
            && AXValueGetValue(size, AX_SIZE, ptr::from_mut(&mut dimensions).cast()) != 0)
            .then_some(NSRect::new(origin, dimensions))
    }
}
