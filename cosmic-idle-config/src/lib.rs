use cosmic_config::{CosmicConfigEntry, cosmic_config_derive::CosmicConfigEntry};
use serde::{Deserialize, Serialize};
use std::{process::Command, sync::OnceLock};

#[derive(Debug, Deserialize, Serialize, Clone, CosmicConfigEntry)]
pub struct CosmicIdleConfig {
    /// Screen off idle time, in ms
    pub screen_off_time: Option<u32>,
    /// Suspend idle time when on battery, in ms
    pub suspend_on_battery_time: Option<u32>,
    /// Suspend idle time when on ac, in ms
    pub suspend_on_ac_time: Option<u32>,
    /// WMDE: lock the session once the screen has been turned off for inactivity
    pub lock_on_screen_off: bool,
}

/// WMDE: true when the system runs in a virtual machine, asked of systemd once per process.
fn in_virtual_machine() -> bool {
    static IN_VM: OnceLock<bool> = OnceLock::new();
    *IN_VM.get_or_init(|| {
        Command::new("systemd-detect-virt")
            .args(["--vm", "--quiet"])
            .status()
            .is_ok_and(|status| status.success())
    })
}

impl Default for CosmicIdleConfig {
    fn default() -> Self {
        // WMDE: a virtual machine does not suspend on idle unless the user sets a time. Where
        // the guest clock runs on through suspend (VirtualBox), systemd finds the watchdog of
        // logind overdue on wakeup and may kill it. NetworkManager then never hears that the
        // sleep is over and keeps the network off.
        let suspend = |minutes: u32| (!in_virtual_machine()).then_some(minutes * 60 * 1000);
        Self {
            screen_off_time: Some(15 * 60 * 1000),
            suspend_on_battery_time: suspend(15),
            suspend_on_ac_time: suspend(30),
            lock_on_screen_off: true,
        }
    }
}
