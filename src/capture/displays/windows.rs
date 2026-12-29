use anyhow::{Context, Result};
use windows_capture::monitor::Monitor;

use super::DisplayInfo;

/// Enumerate active Windows displays using the monitor metadata API provided by
/// windows-capture. No frames are acquired and no GPU-to-CPU transfer occurs here.
pub fn enumerate_displays() -> Result<Vec<DisplayInfo>> {
    let monitors = Monitor::enumerate().context("failed to enumerate Windows displays")?;
    let primary = Monitor::primary().ok();

    monitors
        .into_iter()
        .map(|monitor| {
            let index = monitor.index().context("failed to read display index")?;
            let device_name = monitor
                .device_name()
                .context("failed to read display device name")?;
            let width = monitor.width().context("failed to read display width")?;
            let height = monitor.height().context("failed to read display height")?;
            let refresh_rate_hz = monitor
                .refresh_rate()
                .context("failed to read display refresh rate")?;

            Ok(DisplayInfo {
                index,
                device_name,
                friendly_name: monitor.name().ok(),
                width,
                height,
                refresh_rate_hz,
                is_primary: primary.as_ref().is_some_and(|item| *item == monitor),
            })
        })
        .collect()
}
