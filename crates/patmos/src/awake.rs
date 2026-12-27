//! Keep the computer awake while the projection is shown.
//!
//! Linux asks logind through `systemd-inhibit`. Windows uses `SetThreadExecutionState`.
//! macOS takes an IOKit display-sleep assertion. Tests use [`Fake`].

/// Asks the system to keep the display on, and lets it sleep again.
pub(crate) trait DisplayHold {
    fn hold(&mut self) -> Result<(), String>;
    fn release(&mut self);
}

/// Holds the display while the projection is shown.
pub(crate) struct KeepAwake {
    hold: Box<dyn DisplayHold>,
    held: bool,
    refused: bool,
}

impl KeepAwake {
    pub(crate) fn system() -> Self {
        Self::new(system_hold())
    }

    pub(crate) fn new(hold: impl DisplayHold + 'static) -> Self {
        Self {
            hold: Box::new(hold),
            held: false,
            refused: false,
        }
    }

    /// Match the projection: hold while it is shown, release when it is hidden.
    /// A failure is logged once until the projection is hidden.
    pub(crate) fn sync(&mut self, shown: bool) {
        if shown {
            if self.held || self.refused {
                return;
            }
            match self.hold.hold() {
                Ok(()) => self.held = true,
                Err(err) => {
                    log::warn!("could not keep the display awake: {err}");
                    self.refused = true;
                }
            }
        } else {
            self.refused = false;
            self.close();
        }
    }

    /// Release the hold, if one is taken. Used when Patmos closes.
    pub(crate) fn close(&mut self) {
        if self.held {
            self.hold.release();
            self.held = false;
        }
    }

    #[cfg(test)]
    pub(crate) fn held(&self) -> bool {
        self.held
    }
}

impl Drop for KeepAwake {
    fn drop(&mut self) {
        self.close();
    }
}

/// A stand-in for the system, for tests.
#[cfg(test)]
#[derive(Default)]
pub(crate) struct Fake {
    held: bool,
}

#[cfg(test)]
impl DisplayHold for Fake {
    fn hold(&mut self) -> Result<(), String> {
        self.held = true;
        Ok(())
    }

    fn release(&mut self) {
        self.held = false;
    }
}

fn system_hold() -> impl DisplayHold {
    #[cfg(test)]
    {
        Fake::default()
    }
    #[cfg(all(not(test), target_os = "linux"))]
    {
        linux::Hold::default()
    }
    #[cfg(all(not(test), target_os = "windows"))]
    {
        windows::Hold::default()
    }
    #[cfg(all(not(test), target_os = "macos"))]
    {
        macos::Hold::default()
    }
    #[cfg(all(
        not(test),
        not(any(target_os = "linux", target_os = "windows", target_os = "macos"))
    ))]
    {
        Unsupported
    }
}

#[cfg(all(
    not(test),
    not(any(target_os = "linux", target_os = "windows", target_os = "macos"))
))]
struct Unsupported;

#[cfg(all(
    not(test),
    not(any(target_os = "linux", target_os = "windows", target_os = "macos"))
))]
impl DisplayHold for Unsupported {
    fn hold(&mut self) -> Result<(), String> {
        Err("this system has no display hold".to_owned())
    }

    fn release(&mut self) {}
}

#[cfg(all(not(test), target_os = "linux"))]
mod linux {
    use std::process::{Child, Command, Stdio};

    use super::DisplayHold;

    #[derive(Default)]
    pub(super) struct Hold {
        child: Option<Child>,
    }

    impl DisplayHold for Hold {
        fn hold(&mut self) -> Result<(), String> {
            self.release();
            let mut child = Command::new("systemd-inhibit")
                .args([
                    "--what=idle:sleep",
                    "--who=Patmos",
                    "--why=Projection shown",
                    "--mode=block",
                    "sleep",
                    "infinity",
                ])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|err| format!("systemd-inhibit: {err}"))?;
            match child.try_wait() {
                Ok(Some(status)) => Err(format!("systemd-inhibit exited: {status}")),
                Ok(None) => {
                    self.child = Some(child);
                    Ok(())
                }
                Err(err) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    Err(format!("systemd-inhibit: {err}"))
                }
            }
        }

        fn release(&mut self) {
            if let Some(mut child) = self.child.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    impl Drop for Hold {
        fn drop(&mut self) {
            self.release();
        }
    }
}

#[cfg(all(not(test), target_os = "windows"))]
mod windows {
    use windows_sys::Win32::System::Power::{
        ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState,
    };

    use super::DisplayHold;

    #[derive(Default)]
    pub(super) struct Hold {
        held: bool,
    }

    impl DisplayHold for Hold {
        fn hold(&mut self) -> Result<(), String> {
            let previous = unsafe {
                SetThreadExecutionState(ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED)
            };
            if previous == 0 {
                Err("SetThreadExecutionState failed".to_owned())
            } else {
                self.held = true;
                Ok(())
            }
        }

        fn release(&mut self) {
            if self.held {
                unsafe {
                    SetThreadExecutionState(ES_CONTINUOUS);
                }
                self.held = false;
            }
        }
    }

    impl Drop for Hold {
        fn drop(&mut self) {
            self.release();
        }
    }
}

#[cfg(all(not(test), target_os = "macos"))]
mod macos {
    use objc2_core_foundation::{CFRetained, CFString};

    use super::DisplayHold;

    const LEVEL_ON: u32 = 255;
    const SUCCESS: i32 = 0;

    #[derive(Default)]
    pub(super) struct Hold {
        id: Option<u32>,
    }

    impl DisplayHold for Hold {
        fn hold(&mut self) -> Result<(), String> {
            self.release();
            let kind = CFString::from_static_str("PreventUserIdleDisplaySleep");
            let name = CFString::from_static_str("Patmos");
            let mut id = 0u32;
            let status = unsafe {
                IOPMAssertionCreateWithName(
                    CFRetained::as_ptr(&kind).as_ptr(),
                    LEVEL_ON,
                    CFRetained::as_ptr(&name).as_ptr(),
                    &mut id,
                )
            };
            if status == SUCCESS {
                self.id = Some(id);
                Ok(())
            } else {
                Err(format!("IOPMAssertionCreateWithName: {status}"))
            }
        }

        fn release(&mut self) {
            if let Some(id) = self.id.take() {
                unsafe {
                    IOPMAssertionRelease(id);
                }
            }
        }
    }

    impl Drop for Hold {
        fn drop(&mut self) {
            self.release();
        }
    }

    #[link(name = "IOKit", kind = "framework")]
    unsafe extern "C" {
        fn IOPMAssertionCreateWithName(
            assertion_type: *const CFString,
            assertion_level: u32,
            assertion_name: *const CFString,
            assertion_id: *mut u32,
        ) -> i32;
        fn IOPMAssertionRelease(assertion_id: u32) -> i32;
    }
}

#[cfg(test)]
mod tests {
    use super::{Fake, KeepAwake};

    #[test]
    fn the_display_is_held_with_the_projection_and_released_without_it_and_on_exit() {
        let mut awake = KeepAwake::new(Fake::default());
        awake.sync(true);
        assert!(awake.held(), "held while the projection is shown");
        awake.sync(false);
        assert!(!awake.held(), "released when the projection is hidden");
        awake.sync(true);
        assert!(awake.held(), "held again when the projection returns");
        awake.close();
        assert!(!awake.held(), "released on exit");
    }
}
