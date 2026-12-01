use std::fs;
use std::path::Path;

const VR_VENDORS: [(&str, &str); 3] = [("28de", "Valve"), ("2833", "Oculus"), ("0bb4", "HTC")];
const CONTROLLER_NAMES: [&str; 5] = ["controller", "knuckles", "touch", "wand", "motion"];
const HEADSET_NAMES: [&str; 12] = [
    "hmd", "headset", "index", "quest", "vive", "rift", "pico", "beyond", "reverb", "odyssey",
    "varjo", "focus",
];
const BLUETOOTH_BUS: &str = "0005";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DeviceKind {
    Controller,
    Headset,
}

impl DeviceKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Controller => "Controller",
            Self::Headset => "Headset",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub kind: DeviceKind,
    pub name: String,
    pub vendor: String,
    pub connection: &'static str,
    pub serial: String,
}

#[derive(Debug, Clone, Default)]
pub struct Devices(Vec<Device>);

impl Devices {
    pub fn headsets(&self) -> Vec<&Device> {
        self.of(DeviceKind::Headset)
    }

    pub fn controllers(&self) -> Vec<&Device> {
        self.of(DeviceKind::Controller)
    }

    pub fn of(&self, kind: DeviceKind) -> Vec<&Device> {
        self.0.iter().filter(|device| device.kind == kind).collect()
    }

    pub fn all(&self) -> &[Device] {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn described(&self, kind: DeviceKind) -> String {
        let found = self.of(kind);
        let Some(first) = found.first() else {
            return "None seen".to_owned();
        };
        if found.iter().all(|device| device.name == first.name) {
            let count = found.len();
            return format!(
                "{} ×{count} ({}, {})",
                first.name, first.vendor, first.connection
            );
        }
        let names = found
            .iter()
            .map(|device| device.name.clone())
            .collect::<Vec<_>>()
            .join(", ");
        format!("{names} ({})", first.vendor)
    }
}

pub fn scan(usb_devices: &Path, hid_devices: &Path) -> Devices {
    let mut found: Vec<Device> = hidraw_devices(hid_devices)
        .into_iter()
        .chain(usb_devices_at(usb_devices))
        .collect();
    found.sort_by_key(|device| {
        (
            device.kind,
            device.name.to_lowercase(),
            device.connection,
            device.serial.clone(),
        )
    });
    found.dedup_by(|device, earlier| {
        device.kind == earlier.kind
            && device.name.eq_ignore_ascii_case(&earlier.name)
            && device.connection == earlier.connection
            && device.serial == earlier.serial
    });
    Devices(found)
}

pub fn classify(name: &str) -> Option<DeviceKind> {
    let name = name.to_ascii_lowercase();
    if CONTROLLER_NAMES.iter().any(|word| name.contains(word)) {
        Some(DeviceKind::Controller)
    } else if HEADSET_NAMES.iter().any(|word| name.contains(word)) {
        Some(DeviceKind::Headset)
    } else {
        None
    }
}

fn hidraw_devices(devices: &Path) -> Vec<Device> {
    let Ok(entries) = fs::read_dir(devices) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| fs::read_to_string(entry.path().join("device/uevent")).ok())
        .filter_map(|uevent| hid_device(&uevent))
        .collect()
}

fn hid_device(uevent: &str) -> Option<Device> {
    let value_of = |key: &str| {
        uevent
            .lines()
            .find_map(|line| line.strip_prefix(key))
            .map(str::to_owned)
    };
    let name = value_of("HID_NAME=")?;
    let kind = classify(&name)?;
    let id = value_of("HID_ID=").unwrap_or_default();
    let vendor_id = id
        .split(':')
        .nth(1)
        .unwrap_or_default()
        .to_ascii_lowercase();
    let vendor = vendor_name(trailing_id(&vendor_id)).unwrap_or_else(|| "Unknown maker".to_owned());
    let connection = if id.split(':').next() == Some(BLUETOOTH_BUS) {
        "Bluetooth"
    } else {
        "USB"
    };
    Some(Device {
        kind,
        name,
        vendor,
        connection,
        serial: value_of("HID_UNIQ=").unwrap_or_default(),
    })
}

fn usb_devices_at(devices: &Path) -> Vec<Device> {
    let Ok(entries) = fs::read_dir(devices) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .chars()
                .all(|character| character != ':')
        })
        .filter_map(|entry| usb_device(&entry.path()))
        .collect()
}

fn usb_device(device: &Path) -> Option<Device> {
    let attribute = |name: &str| fs::read_to_string(device.join(name)).ok();
    let vendor_id = attribute("idVendor")?.trim().to_owned();
    let vendor = vendor_name(&vendor_id)?;
    let product = attribute("product").unwrap_or_default().trim().to_owned();
    let name = if product.is_empty() {
        format!("{vendor} device")
    } else {
        product
    };
    Some(Device {
        kind: classify(&name)?,
        name,
        vendor,
        connection: "USB",
        serial: attribute("serial").unwrap_or_default().trim().to_owned(),
    })
}

fn vendor_name(vendor_id: &str) -> Option<String> {
    VR_VENDORS
        .iter()
        .find(|(id, _)| *id == vendor_id)
        .map(|(_, name)| (*name).to_owned())
}

fn trailing_id(identifier: &str) -> &str {
    let start = identifier.len().saturating_sub(4);
    &identifier[start..]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let directory = std::env::temp_dir()
                .join(format!("quadra-vr-devices-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&directory);
            fs::create_dir_all(&directory).unwrap();
            Self(directory)
        }

        fn file(&self, path: &str, contents: &str) {
            let path = self.0.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn tells_controllers_apart_from_headsets() {
        assert_eq!(
            classify("Valve Index Controller"),
            Some(DeviceKind::Controller)
        );
        assert_eq!(classify("Valve Index HMD"), Some(DeviceKind::Headset));
        assert_eq!(classify("Oculus Quest 3"), Some(DeviceKind::Headset));
        assert_eq!(
            classify("Meta Quest Touch Pro"),
            Some(DeviceKind::Controller)
        );
        assert_eq!(classify("Wireless Keyboard"), None);
    }

    #[test]
    fn reads_controllers_and_headsets_from_hid_and_usb() {
        let scratch = Scratch::new("mixed");
        scratch.file(
            "hid/hidraw0/device/uevent",
            "HID_ID=0003:000028DE:00002012\nHID_NAME=Valve Index Controller\nHID_UNIQ=LEFT\n",
        );
        scratch.file(
            "hid/hidraw1/device/uevent",
            "HID_ID=0005:000028DE:00002013\nHID_NAME=Valve Index Controller\nHID_UNIQ=RIGHT\n",
        );
        scratch.file("usb/1-1/idVendor", "28de\n");
        scratch.file("usb/1-1/product", "Valve Index HMD\n");
        scratch.file("usb/1-1:1.0/idVendor", "28de\n");
        scratch.file("usb/2-1/idVendor", "046d\n");
        scratch.file("usb/2-1/product", "USB Receiver\n");

        let devices = scan(&scratch.0.join("usb"), &scratch.0.join("hid"));

        assert_eq!(devices.headsets().len(), 1);
        assert_eq!(devices.headsets()[0].name, "Valve Index HMD");
        assert_eq!(devices.controllers().len(), 2);
        assert_eq!(devices.controllers()[0].connection, "Bluetooth");
        assert_eq!(devices.controllers()[1].connection, "USB");
        assert_eq!(
            devices.described(DeviceKind::Headset),
            "Valve Index HMD ×1 (Valve, USB)"
        );
        assert_eq!(
            devices.described(DeviceKind::Controller),
            "Valve Index Controller ×2 (Valve, Bluetooth)"
        );
    }

    #[test]
    fn ignores_hardware_that_is_not_vr() {
        let scratch = Scratch::new("keyboard");
        scratch.file(
            "hid/hidraw0/device/uevent",
            "HID_ID=0003:0000046D:0000C52B\nHID_NAME=Logitech USB Receiver\n",
        );
        scratch.file("usb/1-1/idVendor", "046d\n");
        scratch.file("usb/1-1/product", "USB Receiver\n");

        let devices = scan(&scratch.0.join("usb"), &scratch.0.join("hid"));

        assert!(devices.is_empty());
        assert_eq!(devices.described(DeviceKind::Controller), "None seen");
    }
}
