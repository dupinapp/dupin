use objc2::MainThreadMarker;
use objc2_app_kit::{NSAlert, NSAlertSecondButtonReturn, NSAlertStyle, NSApplication, NSEventModifierFlags};
use objc2_foundation::NSString;

pub fn confirm_destructive(message: &str, detail: &str, action: &str) -> bool {
    let Some(mtm) = MainThreadMarker::new() else {
        return false;
    };
    let alert = NSAlert::new(mtm);
    alert.setAlertStyle(NSAlertStyle::Warning);
    alert.setMessageText(&NSString::from_str(message));
    alert.setInformativeText(&NSString::from_str(detail));
    alert.addButtonWithTitle(&NSString::from_str("Cancel"));
    let proceed = alert.addButtonWithTitle(&NSString::from_str(action));
    proceed.setHasDestructiveAction(true);
    if let Some(initial) = action.chars().next() {
        let key: String = initial.to_lowercase().collect();
        proceed.setKeyEquivalent(&NSString::from_str(&key));
        proceed.setKeyEquivalentModifierMask(NSEventModifierFlags::Command);
    }
    #[allow(deprecated)]
    NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
    alert.runModal() == NSAlertSecondButtonReturn
}
