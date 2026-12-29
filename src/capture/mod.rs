//! Capture-domain types and validation, independent from the Windows API layer.

mod config;
pub mod displays;

pub use config::{
    CaptureConfig, CaptureConfigError, CaptureSource, CaptureTarget, FrameRate, VideoSize,
};
