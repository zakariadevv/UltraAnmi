//! Capture-domain types and validation, independent from the Windows API layer.

mod config;\npub mod frame;
pub mod displays;

pub use frame::{FrameInfo, FrameInfoError, PixelFormat};\n\npub use config::{
    CaptureConfig, CaptureConfigError, CaptureSource, CaptureTarget, FrameRate, VideoSize,
};
