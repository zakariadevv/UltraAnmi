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


/// A stable way to identify a display between UI and capture layers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplaySelector<'a> {
    /// The one-based index shown by the display picker.
    Index(usize),
    /// The Windows device identifier (for example, `\\\\.\\DISPLAY1`).
    DeviceName(&'a str),
    /// The monitor currently marked as primary by Windows.
    Primary,
}

/// Resolve a display selector against the latest enumeration.
///
/// Returns `None` when a previously selected display is no longer connected.
/// Callers should refresh the display list rather than silently selecting another monitor.
pub fn resolve_display<'a>(
    displays: &'a [DisplayInfo],
    selector: DisplaySelector<'_>,
) -> Option<&'a DisplayInfo> {
    match selector {
        DisplaySelector::Index(index) => displays.iter().find(|display| display.index == index),
        DisplaySelector::DeviceName(name) => displays
            .iter()
            .find(|display| display.device_name.eq_ignore_ascii_case(name)),
        DisplaySelector::Primary => displays.iter().find(|display| display.is_primary),
    }
}

#[cfg(test)]
mod selector_tests {
    use super::{resolve_display, DisplayInfo, DisplaySelector};

    fn sample_displays() -> [DisplayInfo; 2] {
        [
            DisplayInfo {
                index: 1,
                device_name: r"\\.\DISPLAY1".into(),
                friendly_name: Some("Main".into()),
                width: 1920,
                height: 1080,
                refresh_rate_hz: 60,
                is_primary: true,
            },
            DisplayInfo {
                index: 2,
                device_name: r"\\.\DISPLAY2".into(),
                friendly_name: Some("External".into()),
                width: 3840,
                height: 2160,
                refresh_rate_hz: 144,
                is_primary: false,
            },
        ]
    }

    #[test]
    fn resolves_display_by_one_based_index() {
        let displays = sample_displays();
        assert_eq!(
            resolve_display(&displays, DisplaySelector::Index(2)).map(|item| item.width),
            Some(3840)
        );
    }

    #[test]
    fn resolves_device_name_case_insensitively() {
        let displays = sample_displays();
        assert_eq!(
            resolve_display(&displays, DisplaySelector::DeviceName(r"\\.\display2"))
                .map(|item| item.index),
            Some(2)
        );
    }

    #[test]
    fn resolves_primary_display() {
        let displays = sample_displays();
        assert_eq!(
            resolve_display(&displays, DisplaySelector::Primary).map(|item| item.index),
            Some(1)
        );
    }

    #[test]
    fn stale_selection_does_not_fall_back_to_another_display() {
        let displays = sample_displays();
        assert!(resolve_display(&displays, DisplaySelector::Index(3)).is_none());
    }
}
