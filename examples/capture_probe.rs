//! One-frame Windows Graphics Capture proof of concept.
//!
//! Run on Windows with:
//! `cargo run --example capture_probe`
//!
//! This intentionally saves one PNG through the library's CPU-readable image path.
//! It validates capture-session wiring, not the zero-copy production recording path.

#![cfg(target_os = "windows")]

use windows_capture::capture::{Context, GraphicsCaptureApiHandler};
use windows_capture::encoder::ImageFormat;
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::InternalCaptureControl;
use windows_capture::monitor::Monitor;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
    MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
};

struct CaptureProbe {
    output_path: String,
}

impl GraphicsCaptureApiHandler for CaptureProbe {
    type Flags = String;
    type Error = Box<dyn std::error::Error + Send + Sync>;

    fn new(ctx: Context<Self::Flags>) -> Result<Self, Self::Error> {
        Ok(Self {
            output_path: ctx.flags,
        })
    }

    fn on_frame_arrived(
        &mut self,
        frame: &mut Frame,
        capture_control: InternalCaptureControl,
    ) -> Result<(), Self::Error> {
        frame.save_as_image(&self.output_path, ImageFormat::Png)?;
        tracing::info!(
            width = frame.width(),
            height = frame.height(),
            output = %self.output_path,
            "captured one frame"
        );
        capture_control.stop();
        Ok(())
    }

    fn on_closed(&mut self) -> Result<(), Self::Error> {
        tracing::warn!("capture target closed before the probe completed");
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();

    let monitor = Monitor::primary()?;
    let width = monitor.width()?;
    let height = monitor.height()?;
    tracing::info!(width, height, "starting one-frame capture probe");

    let settings = Settings::new(
        monitor,
        CursorCaptureSettings::WithCursor,
        DrawBorderSettings::WithoutBorder,
        SecondaryWindowSettings::Default,
        MinimumUpdateIntervalSettings::Default,
        DirtyRegionSettings::Default,
        ColorFormat::Bgra8,
        "capture-probe.png".to_owned(),
    );

    CaptureProbe::start(settings)?;
    Ok(())
}
