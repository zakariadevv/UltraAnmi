//! Capture-domain types and validation, independent from the Windows API layer.

mod config;
pub mod frame;
pub mod displays;

pub use frame::{FrameInfo, FrameInfoError, PixelFormat};

pub use config::{
    CaptureConfig, CaptureConfigError, CaptureSource, CaptureTarget, FrameRate, VideoSize,
};
