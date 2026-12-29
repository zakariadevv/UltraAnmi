//! Display discovery and metadata for the capture pipeline.

mod info;

#[cfg(target_os = "windows")]
mod windows;

pub use info::{resolve_display, DisplayInfo, DisplaySelector};

#[cfg(target_os = "windows")]
pub use windows::enumerate_displays;

#[cfg(not(target_os = "windows"))]
pub fn enumerate_displays() -> anyhow::Result<Vec<DisplayInfo>> {
    anyhow::bail!("display enumeration is only available on Windows")
}
