use crate::backend::{self, paths, roblox};
use crate::state::{AppState, Choice, Client, GraphicsReport, HostProfile};
use std::fmt::Write;
use std::fs;
use std::path::Path;

const ENVIRONMENT_PREFIXES: [&str; 11] = [
    "ROSEMARY_",
    "MESA_",
    "VK_",
    "MANGOHUD",
    "__GL",
    "__NV",
    "LIBGL_",
    "ZINK_",
    "XDG_SESSION_TYPE",
    "XDG_CURRENT_DESKTOP",
    "WAYLAND_DISPLAY",
];
const VENDORS: [(&str, &str); 3] = [("0x10de", "NVIDIA"), ("0x1002", "AMD"), ("0x8086", "Intel")];

pub fn quadra_section(state: &AppState) -> String {
    let mut report = String::new();
    let _ = writeln!(report, "Quadra {}", env!("CARGO_PKG_VERSION"));
    let _ = writeln!(
        report,
        "Quadra's Rosemary: {}",
        backend::installed_quadra_rosemary_version().unwrap_or_else(|| "not installed".to_owned())
    );
    let _ = writeln!(report, "Runner: {}", state.runner());
    let _ = writeln!(report, "Prefix: {}", state.prefix());
    let _ = writeln!(report, "Graphics API setting: {}", state.renderer().label());
    let capabilities = state.detected_graphics_capabilities();
    let graphics = state.graphics_report();
    let last_vr = state.last_vr_graphics_report();
    let _ = writeln!(report, "Last graphics backend: {}", graphics.summary());
    let _ = writeln!(
        report,
        "Last VR launch: {}",
        last_vr_launch_status(&last_vr)
    );
    let _ = writeln!(report, "Vulkan: {}", capabilities.vulkan.status());
    let _ = writeln!(
        report,
        "Vulkan device: {}",
        if capabilities.vulkan_device.is_empty() {
            "not detected"
        } else {
            &capabilities.vulkan_device
        }
    );
    let _ = writeln!(
        report,
        "Vulkan version: {}",
        if capabilities.vulkan_version.is_empty() {
            "not detected"
        } else {
            &capabilities.vulkan_version
        }
    );
    let _ = writeln!(
        report,
        "Vulkan driver: {}",
        if capabilities.vulkan_driver.is_empty() {
            "not detected"
        } else {
            &capabilities.vulkan_driver
        }
    );
    if !capabilities.vulkan_note.is_empty() {
        let _ = writeln!(report, "Vulkan devices: {}", capabilities.vulkan_note);
    }
    let _ = writeln!(report, "OpenGL: {}", capabilities.opengl.status());
    if !capabilities.opengl_renderer.is_empty() {
        let _ = writeln!(report, "OpenGL renderer: {}", capabilities.opengl_renderer);
    }
    if !capabilities.opengl_version.is_empty() {
        let _ = writeln!(report, "OpenGL version: {}", capabilities.opengl_version);
    }
    if let Some(vendor) = &capabilities.opengl_egl_vendor {
        let _ = writeln!(report, "OpenGL EGL vendor: {vendor}");
    }
    let _ = writeln!(report, "Zink: {}", capabilities.zink.status());
    if !capabilities.zink_renderer.is_empty() {
        let _ = writeln!(report, "Zink renderer: {}", capabilities.zink_renderer);
    }
    if !capabilities.zink_version.is_empty() {
        let _ = writeln!(report, "Zink OpenGL version: {}", capabilities.zink_version);
    }
    if let Some(vendor) = &capabilities.zink_egl_vendor {
        let _ = writeln!(report, "Mesa EGL vendor: {vendor}");
    }
    let _ = writeln!(report, "Flatpak: {}", crate::utils::is_running_in_flatpak());
    for client in Client::ALL {
        let version = roblox::installed_release(client).map(|release| release.version);
        let _ = writeln!(
            report,
            "{}: {}",
            client.name(),
            version.as_deref().unwrap_or("not installed")
        );
    }
    let _ = writeln!(report, "\n{}", backend::vr_report_summary(state));
    report
}

fn last_vr_launch_status(report: &GraphicsReport) -> String {
    if let Some(error) = &report.vr_error {
        return format!("failed: {error}");
    }
    if report.backend.is_some() {
        return report.summary();
    }
    if report.vr_requested || report.fallback.is_some() {
        return "no usable renderer".to_owned();
    }
    "not launched".to_owned()
}

pub fn hardware_section() -> String {
    let mut report = String::new();
    let _ = writeln!(report, "OS: {}", os_name());
    let _ = writeln!(report, "Kernel: {}", first_line(Path::new("/proc/version")));
    let _ = writeln!(report, "CPU: {}", cpu_description());
    let _ = writeln!(report, "Memory: {}", memory_description());
    for gpu in gpus() {
        let _ = writeln!(report, "GPU: {}", gpu.description());
    }
    let _ = writeln!(report, "Vulkan drivers: {}", vulkan_drivers().join(", "));
    report
}

pub fn host_profile() -> HostProfile {
    let gpu = gpus().into_iter().next().unwrap_or_default();
    HostProfile {
        distro: os_name(),
        kernel: kernel_release(),
        desktop: desktop_name(),
        session: session_type(),
        gpu_vendor: gpu.vendor,
        gpu_model: gpu.device,
        gpu_driver: gpu.driver,
        gpu_driver_version: gpu.driver_version,
    }
}

pub fn environment_section() -> String {
    let mut variables: Vec<(String, String)> = std::env::vars()
        .filter(|(name, _)| {
            ENVIRONMENT_PREFIXES
                .iter()
                .any(|prefix| name.starts_with(prefix))
        })
        .collect();
    variables.sort();
    variables
        .into_iter()
        .map(|(name, value)| format!("{name}={value}\n"))
        .collect()
}

pub fn log_file() -> std::path::PathBuf {
    paths::logs_directory().join("roblox.log")
}

fn os_name() -> String {
    let release = fs::read_to_string("/etc/os-release").unwrap_or_default();
    let id = release
        .lines()
        .find_map(|line| line.strip_prefix("ID="))
        .map(|id| id.trim_matches('"'))
        .unwrap_or("linux");
    let version = release
        .lines()
        .find_map(|line| line.strip_prefix("VERSION_ID="))
        .map(|version| {
            version
                .trim_matches('"')
                .chars()
                .filter(|character| {
                    character.is_ascii_alphanumeric() || "._+-".contains(*character)
                })
                .take(24)
                .collect::<String>()
        })
        .unwrap_or_default();
    distro_label(id, &version)
}

fn distro_label(id: &str, version: &str) -> String {
    let name = match id.to_ascii_lowercase().as_str() {
        "almalinux" => "AlmaLinux",
        "alpine" => "Alpine Linux",
        "arch" => "Arch Linux",
        "cachyos" => "CachyOS",
        "centos" => "CentOS",
        "debian" => "Debian",
        "elementary" => "elementary OS",
        "endeavouros" => "EndeavourOS",
        "fedora" => "Fedora Linux",
        "garuda" => "Garuda Linux",
        "gentoo" => "Gentoo",
        "kali" => "Kali Linux",
        "linuxmint" => "Linux Mint",
        "manjaro" => "Manjaro",
        "nixos" => "NixOS",
        "opensuse" | "opensuse-leap" => "openSUSE",
        "opensuse-tumbleweed" => "openSUSE Tumbleweed",
        "pop" => "Pop!_OS",
        "raspbian" => "Raspbian",
        "rhel" => "Red Hat Enterprise Linux",
        "rocky" => "Rocky Linux",
        "slackware" => "Slackware",
        "ubuntu" => "Ubuntu",
        "void" => "Void Linux",
        "zorin" => "Zorin OS",
        _ => "Linux",
    };
    if version.is_empty() {
        name.to_owned()
    } else {
        format!("{name} {version}")
    }
}

fn desktop_name() -> String {
    let value = std::env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| std::env::var("DESKTOP_SESSION"))
        .unwrap_or_default();
    value
        .split([':', '-', '_', ' '])
        .find_map(known_desktop)
        .unwrap_or("Other")
        .to_owned()
}

fn known_desktop(value: &str) -> Option<&'static str> {
    match value.to_ascii_lowercase().as_str() {
        "budgie" => Some("Budgie"),
        "cinnamon" => Some("Cinnamon"),
        "cosmic" => Some("COSMIC"),
        "deepin" => Some("Deepin"),
        "enlightenment" => Some("Enlightenment"),
        "gnome" => Some("GNOME"),
        "hyprland" => Some("Hyprland"),
        "i3" => Some("i3"),
        "kde" | "plasma" | "plasmawaysession" => Some("KDE"),
        "lxde" => Some("LXDE"),
        "lxqt" => Some("LXQt"),
        "mate" => Some("MATE"),
        "openbox" => Some("Openbox"),
        "pantheon" => Some("Pantheon"),
        "sway" => Some("Sway"),
        "unity" => Some("Unity"),
        "xfce" => Some("XFCE"),
        _ => None,
    }
}

fn kernel_release() -> String {
    let release = fs::read_to_string("/proc/sys/kernel/osrelease")
        .ok()
        .map(|release| release.trim().to_owned())
        .filter(|release| !release.is_empty())
        .unwrap_or_else(|| "unknown".to_owned());
    sanitize_kernel(&release)
}

fn sanitize_kernel(release: &str) -> String {
    let prefix = release.split('-').next().unwrap_or(release);
    let kernel: String = prefix
        .chars()
        .filter(|character| character.is_ascii_digit() || *character == '.')
        .take(32)
        .collect();
    if kernel.is_empty() {
        "unknown".to_owned()
    } else {
        kernel
    }
}

fn session_type() -> String {
    let session = std::env::var("XDG_SESSION_TYPE")
        .ok()
        .filter(|session| !session.is_empty())
        .or_else(|| {
            std::env::var_os("WAYLAND_DISPLAY")
                .map(|_| "wayland".to_owned())
                .or_else(|| std::env::var_os("DISPLAY").map(|_| "x11".to_owned()))
        })
        .unwrap_or_default();
    match session.to_ascii_lowercase().as_str() {
        "wayland" => "wayland",
        "x11" => "x11",
        "tty" => "tty",
        _ => "other",
    }
    .to_owned()
}

fn first_line(path: &Path) -> String {
    fs::read_to_string(path)
        .ok()
        .and_then(|contents| contents.lines().next().map(str::to_owned))
        .unwrap_or_else(|| "unknown".to_owned())
}

fn cpu_description() -> String {
    let cpuinfo = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let model = cpuinfo
        .lines()
        .find_map(|line| line.strip_prefix("model name"))
        .and_then(|line| line.split_once(':'))
        .map_or("unknown", |(_, model)| model.trim());
    let threads = std::thread::available_parallelism().map_or(0, |threads| threads.get());
    format!("{model} ({threads} threads)")
}

fn memory_description() -> String {
    let meminfo = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let total_kib: u64 = meminfo
        .lines()
        .find_map(|line| line.strip_prefix("MemTotal:"))
        .and_then(|line| line.split_whitespace().next())
        .and_then(|kib| kib.parse().ok())
        .unwrap_or_default();
    format!("{} MiB", total_kib / 1024)
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Gpu {
    pub vendor: String,
    pub device: String,
    pub driver: String,
    pub driver_version: String,
}

impl Gpu {
    pub fn description(&self) -> String {
        format!("{} {} (driver {})", self.vendor, self.device, self.driver)
    }
}

pub fn gpus() -> Vec<Gpu> {
    let mut gpus: Vec<Gpu> = fs::read_dir("/sys/class/drm")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| is_card(&entry.file_name().to_string_lossy()))
        .map(|entry| describe_gpu(&entry.path().join("device")))
        .collect();
    gpus.sort_by_cached_key(Gpu::description);
    gpus
}

fn is_card(name: &str) -> bool {
    name.strip_prefix("card")
        .is_some_and(|number| !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()))
}

fn describe_gpu(device: &Path) -> Gpu {
    let attribute = |name: &str| first_line(&device.join(name));
    let vendor_id = attribute("vendor");
    let vendor = VENDORS
        .iter()
        .find(|(id, _)| *id == vendor_id)
        .map_or(vendor_id.as_str(), |(_, name)| name);
    let driver = fs::read_link(device.join("driver")).ok().and_then(|link| {
        link.file_name()
            .map(|name| name.to_string_lossy().into_owned())
    });
    let device_id = attribute("device");
    let device_name = if device_id.starts_with("0x") {
        pci_model(&vendor_id, &device_id).unwrap_or(device_id)
    } else {
        device_id
    };
    Gpu {
        vendor: vendor.to_owned(),
        device: device_name,
        driver: driver.unwrap_or_else(|| "unknown".to_owned()),
        driver_version: first_line(&device.join("driver/module/version")),
    }
}

fn pci_model(vendor: &str, device: &str) -> Option<String> {
    let vendor = vendor.trim_start_matches("0x");
    let device = device.trim_start_matches("0x");
    ["/usr/share/hwdata/pci.ids", "/usr/share/misc/pci.ids"]
        .iter()
        .filter_map(|path| fs::read_to_string(path).ok())
        .find_map(|contents| lookup_pci(&contents, vendor, device))
}

fn lookup_pci(contents: &str, vendor: &str, device: &str) -> Option<String> {
    let mut in_vendor = false;
    for line in contents.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if !line.starts_with('\t') {
            in_vendor = line
                .split_whitespace()
                .next()
                .is_some_and(|id| id.eq_ignore_ascii_case(vendor));
            continue;
        }
        if !in_vendor {
            continue;
        }
        let entry = line.trim_start();
        let Some((id, name)) = entry.split_once(char::is_whitespace) else {
            continue;
        };
        if id.eq_ignore_ascii_case(device) && !name.trim().is_empty() {
            return Some(name.trim().to_owned());
        }
    }
    None
}

pub fn vulkan_drivers() -> Vec<String> {
    let mut drivers: Vec<String> = ["/usr/share/vulkan/icd.d", "/etc/vulkan/icd.d"]
        .iter()
        .flat_map(|directory| fs::read_dir(directory).into_iter().flatten().flatten())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    drivers.sort();
    drivers
}

#[cfg(test)]
mod tests {
    use super::{distro_label, is_card, last_vr_launch_status, lookup_pci, sanitize_kernel};
    use crate::state::{GraphicsBackend, GraphicsReport};

    #[test]
    fn reports_failed_vr_attempts_instead_of_a_desktop_backend() {
        let failed = GraphicsReport {
            vr_requested: true,
            backend: Some(GraphicsBackend::Vulkan),
            vr_error: Some("No VR headset is connected".to_owned()),
            ..GraphicsReport::default()
        };
        assert_eq!(
            last_vr_launch_status(&failed),
            "failed: No VR headset is connected"
        );

        let successful = GraphicsReport {
            vr_active: true,
            backend: Some(GraphicsBackend::Zink),
            ..GraphicsReport::default()
        };
        assert_eq!(last_vr_launch_status(&successful), "OpenGL via Zink");
        assert_eq!(
            last_vr_launch_status(&GraphicsReport::default()),
            "not launched"
        );
    }

    #[test]
    fn recognises_only_gpu_card_entries() {
        assert!(is_card("card0"));
        assert!(!is_card("card0-HDMI-A-1"));
        assert!(!is_card("renderD128"));
        assert!(!is_card("card"));
    }

    #[test]
    fn distro_labels_stay_canonical() {
        assert_eq!(distro_label("fedora", "42"), "Fedora Linux 42");
        assert_eq!(distro_label("cachyos", ""), "CachyOS");
        assert_eq!(distro_label("unknown-id", ""), "Linux");
    }

    #[test]
    fn kernel_local_suffixes_stay_private() {
        assert_eq!(sanitize_kernel("6.15.4-alice"), "6.15.4");
        assert_eq!(sanitize_kernel("unknown"), "unknown");
        assert_eq!(sanitize_kernel("6.15.4-arch1-1"), "6.15.4");
    }

    #[test]
    fn pci_models_are_read_from_the_ids_database() {
        let ids = "10de  NVIDIA Corporation\n\t2482  GA104 [GeForce RTX 3070]\n\t2484  GA104 [GeForce RTX 3070 Ti]\n1002  Advanced Micro Devices, Inc. [AMD/ATI]\n\t73ff  Navi 23 [Radeon RX 6600/6600 XT/6600M]\n";
        assert_eq!(
            lookup_pci(ids, "10de", "2482").as_deref(),
            Some("GA104 [GeForce RTX 3070]")
        );
        assert_eq!(
            lookup_pci(ids, "1002", "73ff").as_deref(),
            Some("Navi 23 [Radeon RX 6600/6600 XT/6600M]")
        );
        assert_eq!(lookup_pci(ids, "10de", "ffff"), None);
    }
}
