use thiserror::Error;

/// A requested output frame size. Dimensions are expressed in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoSize {
    pub width: u32,
    pub height: u32,
}

impl VideoSize {
    pub const HD_720: Self = Self { width: 1280, height: 720 };
    pub const FULL_HD: Self = Self { width: 1920, height: 1080 };
    pub const QHD: Self = Self { width: 2560, height: 1440 };
    pub const UHD_4K: Self = Self { width: 3840, height: 2160 };
}

/// Frames per second requested from the capture pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameRate(u16);

impl FrameRate {
    pub fn new(value: u16) -> Result<Self, CaptureConfigError> {
        if (1..=240).contains(&value) {
            Ok(Self(value))
        } else {
            Err(CaptureConfigError::InvalidFrameRate(value))
        }
    }

    pub const fn get(self) -> u16 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureTarget {
    PrimaryDisplay,
    Display(String),
    Window(String),
    Region { x: i32, y: i32, width: u32, height: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureSource {
    /// Windows Graphics Capture. Preferred for window capture and modern Windows.
    WindowsGraphicsCapture,
    /// DXGI Desktop Duplication. Intended for high-throughput display capture.
    DxgiDesktopDuplication,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureConfig {
    pub target: CaptureTarget,
    pub output_size: VideoSize,
    pub frame_rate: FrameRate,
    pub source: CaptureSource,
    pub include_cursor: bool,
}

impl CaptureConfig {
    pub fn validate(&self) -> Result<(), CaptureConfigError> {
        let size = self.output_size;
        if !(16..=16_384).contains(&size.width) || !(16..=16_384).contains(&size.height) {
            return Err(CaptureConfigError::InvalidDimensions {
                width: size.width,
                height: size.height,
            });
        }

        if let CaptureTarget::Region { width, height, .. } = &self.target {
            if *width == 0 || *height == 0 {
                return Err(CaptureConfigError::EmptyRegion);
            }
        }

        Ok(())
    }
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum CaptureConfigError {
    #[error("frame rate {0} FPS is outside the supported request range (1..=240)")]
    InvalidFrameRate(u16),
    #[error("invalid output dimensions: {width}x{height}; each dimension must be 16..=16384")]
    InvalidDimensions { width: u32, height: u32 },
    #[error("capture region must have a non-zero width and height")]
    EmptyRegion,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(target: CaptureTarget, output_size: VideoSize, fps: u16) -> CaptureConfig {
        CaptureConfig {
            target,
            output_size,
            frame_rate: FrameRate::new(fps).unwrap(),
            source: CaptureSource::DxgiDesktopDuplication,
            include_cursor: true,
        }
    }

    #[test]
    fn accepts_common_4k60_configuration() {
        let request = config(CaptureTarget::PrimaryDisplay, VideoSize::UHD_4K, 60);
        assert_eq!(request.validate(), Ok(()));
        assert_eq!(request.frame_rate.get(), 60);
    }

    #[test]
    fn rejects_zero_and_excessive_frame_rates() {
        assert_eq!(FrameRate::new(0), Err(CaptureConfigError::InvalidFrameRate(0)));
        assert_eq!(FrameRate::new(241), Err(CaptureConfigError::InvalidFrameRate(241)));
    }

    #[test]
    fn rejects_dimensions_outside_safe_bounds() {
        let request = config(
            CaptureTarget::PrimaryDisplay,
            VideoSize { width: 0, height: 1080 },
            60,
        );
        assert!(matches!(request.validate(), Err(CaptureConfigError::InvalidDimensions { .. })));
    }

    #[test]
    fn rejects_empty_capture_regions() {
        let request = config(
            CaptureTarget::Region { x: 0, y: 0, width: 0, height: 400 },
            VideoSize::FULL_HD,
            30,
        );
        assert_eq!(request.validate(), Err(CaptureConfigError::EmptyRegion));
    }

    #[test]
    fn accepts_window_capture_request() {
        let request = config(
            CaptureTarget::Window("window-token".into()),
            VideoSize::FULL_HD,
            30,
        );
        assert_eq!(request.validate(), Ok(()));
    }
}
