//! Metadata describing a captured video frame.
//!
//! This type deliberately owns no pixel buffer. It is the stable boundary between
//! capture callbacks and downstream scheduling/encoding code.

use std::time::Duration;

use thiserror::Error;

/// Pixel layout of a frame buffer supplied by a capture backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    /// 8-bit blue, green, red, alpha channels in memory order.
    Bgra8,
    /// 8-bit red, green, blue, alpha channels in memory order.
    Rgba8,
}

/// Timing and geometry metadata for one frame in a recording session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameInfo {
    /// Zero-based frame sequence number within the session.
    pub sequence: u64,
    /// Monotonic timestamp relative to the session start.
    pub timestamp: Duration,
    /// Frame dimensions in physical pixels.
    pub width: u32,
    pub height: u32,
    /// Pixel layout of the associated buffer.
    pub pixel_format: PixelFormat,
}

impl FrameInfo {
    /// Construct validated frame metadata.
    pub fn new(
        sequence: u64,
        timestamp: Duration,
        width: u32,
        height: u32,
        pixel_format: PixelFormat,
    ) -> Result<Self, FrameInfoError> {
        if width == 0 || height == 0 {
            return Err(FrameInfoError::EmptyDimensions { width, height });
        }

        Ok(Self {
            sequence,
            timestamp,
            width,
            height,
            pixel_format,
        })
    }

    /// Number of pixels represented by this frame.
    pub fn pixel_count(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }
}

/// Invalid frame metadata supplied by a capture backend.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum FrameInfoError {
    #[error("frame dimensions must be non-zero, got {width}x{height}")]
    EmptyDimensions { width: u32, height: u32 },
}

#[cfg(test)]
mod tests {
    use super::{FrameInfo, FrameInfoError, PixelFormat};
    use std::time::Duration;

    #[test]
    fn accepts_4k_bgra_frame_metadata() {
        let frame = FrameInfo::new(
            7,
            Duration::from_millis(116),
            3840,
            2160,
            PixelFormat::Bgra8,
        )
        .unwrap();

        assert_eq!(frame.sequence, 7);
        assert_eq!(frame.pixel_count(), 8_294_400);
        assert_eq!(frame.timestamp, Duration::from_millis(116));
    }

    #[test]
    fn rejects_zero_width_or_height() {
        assert_eq!(
            FrameInfo::new(0, Duration::ZERO, 0, 1080, PixelFormat::Bgra8),
            Err(FrameInfoError::EmptyDimensions {
                width: 0,
                height: 1080,
            })
        );
        assert!(FrameInfo::new(0, Duration::ZERO, 1920, 0, PixelFormat::Rgba8).is_err());
    }

    #[test]
    fn supports_large_dimensions_without_pixel_count_overflow() {
        let frame = FrameInfo::new(
            0,
            Duration::ZERO,
            u32::MAX,
            u32::MAX,
            PixelFormat::Rgba8,
        )
        .unwrap();

        assert_eq!(
            frame.pixel_count(),
            u64::from(u32::MAX) * u64::from(u32::MAX)
        );
    }
}
