//! One-frame Windows Graphics Capture probe.
//!
//! Examples:
//!   cargo run --example capture_probe
//!   cargo run --example capture_probe -- --list-displays
//!   cargo run --example capture_probe -- --display-index 2 --output second-monitor.png
//!
//! This writes one PNG through a CPU-readable image path. It validates the
//! Windows Graphics Capture session wiring, not the production zero-copy path.

#![cfg(target_os = "windows")]

use std::error::Error;
use std::io;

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
    type Error = Box<dyn Error + Send + Sync>;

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

#[derive(Debug)]
struct Options {
    display_index: Option<usize>,
    output_path: String,
    list_displays: bool,
}

fn parse_options() -> Result<Options, Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let mut options = Options {
        display_index: None,
        output_path: "capture-probe.png".to_owned(),
        list_displays: false,
    };

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--list-displays" => options.list_displays = true,
            "--display-index" => {
                let value = args.next().ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidInput, "missing value for --display-index")
                })?;
                let index = value.parse::<usize>().map_err(|_| {
                    io::Error::new(io::ErrorKind::InvalidInput, "--display-index must be a positive integer")
                })?;
                if index == 0 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "--display-index is one-based and cannot be zero",
                    )
                    .into());
                }
                options.display_index = Some(index);
            }
            "--output" => {
                options.output_path = args.next().ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidInput, "missing value for --output")
                })?;
            }
            "--help" | "-h" => {
                println!("Usage: capture_probe [--list-displays] [--display-index N] [--output FILE]");
                std::process::exit(0);
            }
            unknown => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("unknown argument: {unknown}; use --help"),
                )
                .into());
            }
        }
    }

    Ok(options)
}

fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();

    let options = parse_options()?;
    let monitors = Monitor::enumerate()?;

    if options.list_displays {
        for monitor in &monitors {
            tracing::info!(
                index = monitor.index()?,
                device = %monitor.device_name()?,
                name = ?monitor.name().ok(),
                width = monitor.width()?,
                height = monitor.height()?,
                refresh_rate_hz = monitor.refresh_rate()?,
                "available display"
            );
        }
        return Ok(());
    }

    let monitor = match options.display_index {
        Some(requested_index) => monitors
            .into_iter()
            .find(|monitor| monitor.index().ok() == Some(requested_index))
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("display index {requested_index} is not currently available; run with --list-displays"),
                )
            })?,
        None => Monitor::primary()?,
    };

    let width = monitor.width()?;
    let height = monitor.height()?;
    tracing::info!(
        width,
        height,
        output = %options.output_path,
        "starting one-frame capture probe"
    );

    let settings = Settings::new(
        monitor,
        CursorCaptureSettings::WithCursor,
        DrawBorderSettings::WithoutBorder,
        SecondaryWindowSettings::Default,
        MinimumUpdateIntervalSettings::Default,
        DirtyRegionSettings::Default,
        ColorFormat::Bgra8,
        options.output_path,
    );

    CaptureProbe::start(settings)?;
    Ok(())
}
