use mirajazz::{
    device::DeviceQuery,
    types::{HidDeviceInfo, ImageFormat, ImageMirroring, ImageMode, ImageRotation},
};

// Device namespace: must be unique between all the plugins, 2 characters long and match `DeviceNamespace` field in `manifest.json`
// Previously used "99" from the source project akp153, now changed to "d6" for this plugin
pub const DEVICE_NAMESPACE: &str = "d6";

pub const ROW_COUNT: usize = 3;
pub const COL_COUNT: usize = 5;
pub const KEY_COUNT: usize = ROW_COUNT * COL_COUNT;
pub const ENCODER_COUNT: usize = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    AMPGD6,
    AMPGD6V2,
}

pub const FIFINE_VID: u16 = 0x3142;
pub const AMPGD6_PID: u16 = 0x0007;
/// Second hardware revision of the FIFINE Ampligame D6 (D6 Pro).
/// Same 15-key layout, but the HID descriptor declares a 1024-byte
/// output report, so it needs the larger-packet protocol.
pub const AMPGD6_PID_V2: u16 = 0x0060;

// Map all queries to usage page 65440 and usage id 1 for now
pub const AMPGD6_QUERY: DeviceQuery = DeviceQuery::new(65440, 1, FIFINE_VID, AMPGD6_PID);
pub const AMPGD6_QUERY_V2: DeviceQuery = DeviceQuery::new(65440, 1, FIFINE_VID, AMPGD6_PID_V2);

pub const QUERIES: [DeviceQuery; 2] = [AMPGD6_QUERY, AMPGD6_QUERY_V2];

impl Kind {
    /// Matches devices VID+PID pairs to correct kinds
    pub fn from_vid_pid(vid: u16, pid: u16) -> Option<Self> {
        match vid {
            FIFINE_VID => match pid {
                AMPGD6_PID => Some(Kind::AMPGD6),
                AMPGD6_PID_V2 => Some(Kind::AMPGD6V2),
                _ => None,
            },
            _ => None,
        }
    }

    /// Returns protocol version used for writes and initialization.
    pub fn write_protocol_version(&self) -> usize {
        match self {
            Self::AMPGD6 => 1,
            // 0060 declares a 1024-byte output report. Protocol v1 pads to
            // 513 bytes and the firmware silently drops every command.
            Self::AMPGD6V2 => 3,
        }
    }

    /// Returns the protocol version expected by the D6 input reports.
    pub fn read_protocol_version(&self) -> usize {
        match self {
            Self::AMPGD6 | Self::AMPGD6V2 => 3,
        }
    }

    /// There is no point relying on manufacturer/device names reported by the USB stack,
    /// so we return custom names for all the kinds of devices
    pub fn human_name(&self) -> &'static str {
        match &self {
            Self::AMPGD6 => "FIFINE Ampligame D6",
            Self::AMPGD6V2 => "FIFINE Ampligame D6 (0060)",
        }
    }

    pub fn image_format(&self, _key: u8) -> ImageFormat {
        // Larger frames get cropped by the device firmware.
        // Keep the conservative size and let the renderer center the source image.
        // The 0060 revision uses the Stream Dock 293V3 key canvas (112x112).
        let size = match self {
            Self::AMPGD6 => (100, 100),
            Self::AMPGD6V2 => (112, 112),
        };

        ImageFormat {
            mode: ImageMode::JPEG,
            size,
            rotation: ImageRotation::Rot180,
            mirror: ImageMirroring::None,
        }
    }

    pub fn supports_brightness(&self) -> bool {
        match self {
            Self::AMPGD6 | Self::AMPGD6V2 => true,
        }
    }

    pub fn supports_keepalive(&self) -> bool {
        match self {
            // The D6 is a Mirabox/Stream Dock clone and puts itself to sleep
            // after a period of inactivity. Without a periodic heartbeat the
            // first button press after idling is swallowed while the device
            // wakes up, so the user has to press twice.
            Self::AMPGD6 | Self::AMPGD6V2 => true,
        }
    }

    pub fn known_singleton_limit(&self) -> bool {
        match self {
            Self::AMPGD6 | Self::AMPGD6V2 => true,
        }
    }

    /// Because "v1" devices all share the same serial number, use custom suffix to be able to connect
    /// two devices with the different revisions at the same time
    pub fn id_suffix(&self) -> &'static str {
        match &self {
            Self::AMPGD6 => "AMPGD6",
            Self::AMPGD6V2 => "AMPGD6V2",
        }
    }
}

/// Returns correct image format for device kind and key
pub fn get_image_format_for_key(kind: &Kind, key: u8) -> ImageFormat {
    kind.image_format(key)
}

#[derive(Debug, Clone)]
pub struct CandidateDevice {
    pub id: String,
    pub dev: HidDeviceInfo,
    pub kind: Kind,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_both_d6_revisions() {
        assert_eq!(
            Kind::from_vid_pid(FIFINE_VID, AMPGD6_PID),
            Some(Kind::AMPGD6)
        );
        assert_eq!(
            Kind::from_vid_pid(FIFINE_VID, AMPGD6_PID_V2),
            Some(Kind::AMPGD6V2)
        );
        assert_eq!(Kind::from_vid_pid(FIFINE_VID, 0x1234), None);
    }

    #[test]
    fn v2_uses_protocol_v3_and_112px_canvas() {
        let kind = Kind::AMPGD6V2;
        assert_eq!(kind.write_protocol_version(), 3);
        assert_eq!(kind.read_protocol_version(), 3);
        assert_eq!(kind.image_format(0).size, (112, 112));
    }
}
