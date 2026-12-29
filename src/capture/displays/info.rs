/// Stable, owned display metadata safe to pass across application layers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayInfo {
    /// One-based index reported by the capture backend.
    pub index: usize,
    /// Device path such as `\\.\DISPLAY1`.
    pub device_name: String,
    /// Human-readable monitor name when Windows can resolve it.
    pub friendly_name: Option<String>,
    /// Current display mode dimensions in physical pixels.
    pub width: u32,
    pub height: u32,
    /// Current refresh rate in hertz.
    pub refresh_rate_hz: u32,
    pub is_primary: bool,
}

#[cfg(test)]
mod tests {
    use super::DisplayInfo;

    #[test]
    fn display_metadata_is_owned_and_comparable() {
        let display = DisplayInfo {
            index: 1,
            device_name: r"\\.\DISPLAY1".into(),
            friendly_name: Some("Primary display".into()),
            width: 3840,
            height: 2160,
            refresh_rate_hz: 60,
            is_primary: true,
        };
        assert_eq!(display.width * display.height, 8_294_400);
        assert!(display.is_primary);
    }
}
