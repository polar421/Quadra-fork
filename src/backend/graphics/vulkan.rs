use ash::vk;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct VulkanDevice {
    pub(super) handle: vk::PhysicalDevice,
    pub(super) name: String,
    pub(super) kind: vk::PhysicalDeviceType,
    pub(super) api: (u32, u32, u32),
    pub(super) driver_version: u32,
    pub(super) extensions: Vec<String>,
    pub(super) graphics_queue: u32,
    pub(super) software: bool,
}

struct InstanceGuard {
    instance: ash::Instance,
}

impl InstanceGuard {
    fn handle(&self) -> &ash::Instance {
        &self.instance
    }
}

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        unsafe { self.instance.destroy_instance(None) };
    }
}

pub(super) fn probe() -> Result<(VulkanDevice, String), String> {
    let previous =
        ["VK_DRIVER_FILES", "VK_ICD_FILENAMES"].map(|name| (name, std::env::var_os(name)));
    unsafe {
        for (name, _) in &previous {
            std::env::remove_var(name);
        }
    }
    let result = probe_with_loader();
    for (name, value) in previous {
        unsafe {
            match value {
                Some(value) => std::env::set_var(name, value),
                None => std::env::remove_var(name),
            }
        }
    }
    result
}

fn probe_with_loader() -> Result<(VulkanDevice, String), String> {
    let entry = unsafe { ash::Entry::load() }
        .map_err(|error| format!("Vulkan loader unavailable: {error}"))?;

    let application_name = c"Quadra graphics probe";
    let application_info = vk::ApplicationInfo::default()
        .application_name(application_name)
        .application_version(vk::make_api_version(0, 0, 1, 0))
        .api_version(vk::make_api_version(0, 1, 0, 0));
    let instance_info = vk::InstanceCreateInfo::default().application_info(&application_info);
    let instance = unsafe { entry.create_instance(&instance_info, None) }
        .map_err(|error| format!("Vulkan instance couldn't be created: {error:?}"))?;
    let instance = InstanceGuard { instance };

    let instance_extensions = unsafe { entry.enumerate_instance_extension_properties(None) }
        .map_err(|error| format!("Vulkan extensions couldn't be read: {error:?}"))?;
    let instance_extension_names: Vec<String> = instance_extensions
        .iter()
        .filter_map(|extension| extension.extension_name_as_c_str().ok())
        .map(|name| name.to_string_lossy().into_owned())
        .collect();
    if !instance_extension_names
        .iter()
        .any(|name| name == "VK_KHR_surface")
    {
        return Err("The Vulkan loader has no surface support (VK_KHR_surface).".to_owned());
    }

    let devices = unsafe { instance.handle().enumerate_physical_devices() }
        .map_err(|error| format!("Vulkan devices couldn't be listed: {error:?}"))?;
    if devices.is_empty() {
        return Err("No Vulkan physical devices were found.".to_owned());
    }

    let mut candidates = Vec::new();
    let mut names = Vec::new();
    for device in devices {
        let properties = unsafe { instance.handle().get_physical_device_properties(device) };
        let name = properties
            .device_name_as_c_str()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|_| "Unknown Vulkan device".to_owned());
        names.push(name.clone());
        let queue_families = unsafe {
            instance
                .handle()
                .get_physical_device_queue_family_properties(device)
        };
        let Some(graphics_queue) = queue_families
            .iter()
            .position(|family| family.queue_flags.contains(vk::QueueFlags::GRAPHICS))
        else {
            continue;
        };
        let extensions = unsafe {
            instance
                .handle()
                .enumerate_device_extension_properties(device)
        }
        .unwrap_or_default()
        .iter()
        .filter_map(|extension| extension.extension_name_as_c_str().ok())
        .map(|name| name.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
        if !extensions
            .iter()
            .any(|extension| extension == "VK_KHR_swapchain")
        {
            continue;
        }
        candidates.push(VulkanDevice {
            handle: device,
            name,
            kind: properties.device_type,
            api: (
                vk::api_version_major(properties.api_version),
                vk::api_version_minor(properties.api_version),
                vk::api_version_patch(properties.api_version),
            ),
            driver_version: properties.driver_version,
            extensions,
            graphics_queue: graphics_queue as u32,
            software: matches!(properties.device_type, vk::PhysicalDeviceType::CPU),
        });
    }

    let Some(device) = candidates
        .into_iter()
        .max_by_key(|device| device_score(device.kind))
    else {
        return Err(
            "No Vulkan device can draw and present on the screen (graphics queue or VK_KHR_swapchain missing)."
                .to_owned(),
        );
    };
    if device.software {
        return Err(
            "Only software Vulkan devices were found, which can't render Roblox.".to_owned(),
        );
    }

    let priorities = [1.0f32];
    let queue_info = vk::DeviceQueueCreateInfo::default()
        .queue_family_index(device.graphics_queue)
        .queue_priorities(&priorities);
    let extension_names = [vk::KHR_SWAPCHAIN_NAME.as_ptr()];
    let device_info = vk::DeviceCreateInfo::default()
        .queue_create_infos(std::slice::from_ref(&queue_info))
        .enabled_extension_names(&extension_names);
    let logical_device = unsafe {
        instance
            .handle()
            .create_device(device.handle, &device_info, None)
    }
    .map_err(|error| format!("Vulkan device couldn't be initialized: {error:?}"))?;
    unsafe { logical_device.destroy_device(None) };
    drop(instance);

    let note = if names.len() > 1 {
        format!(
            "{} Vulkan devices found; using {}.",
            names.len(),
            device.name
        )
    } else {
        String::new()
    };
    Ok((device, note))
}

fn device_score(kind: vk::PhysicalDeviceType) -> u8 {
    match kind {
        vk::PhysicalDeviceType::DISCRETE_GPU => 4,
        vk::PhysicalDeviceType::INTEGRATED_GPU => 3,
        vk::PhysicalDeviceType::VIRTUAL_GPU => 2,
        vk::PhysicalDeviceType::CPU => 1,
        _ => 0,
    }
}

pub(super) fn missing_zink_requirements(device: &VulkanDevice) -> Vec<String> {
    let has = |extension: &str| {
        device
            .extensions
            .iter()
            .any(|available| available == extension)
    };
    let at_least = |major: u32, minor: u32| device.api >= (major, minor, 0);

    let mut missing = Vec::new();
    let required = [
        ("VK_KHR_maintenance1", Some((1, 1))),
        ("VK_KHR_maintenance5", Some((1, 4))),
        ("VK_KHR_create_renderpass2", Some((1, 2))),
        ("VK_KHR_imageless_framebuffer", Some((1, 2))),
        ("VK_KHR_timeline_semaphore", Some((1, 2))),
        ("VK_KHR_dynamic_rendering", Some((1, 3))),
        ("VK_EXT_provoking_vertex", None),
        ("VK_EXT_line_rasterization", None),
        ("VK_KHR_swapchain_mutable_format", None),
        ("VK_EXT_border_color_swizzle", None),
        ("VK_KHR_descriptor_update_template", Some((1, 1))),
        ("VK_KHR_external_memory", Some((1, 1))),
        ("VK_EXT_transform_feedback", None),
        ("VK_EXT_conditional_rendering", None),
        ("VK_EXT_depth_clip_enable", None),
        ("VK_EXT_custom_border_color", None),
    ];
    for (extension, core) in required {
        let promoted = core.is_some_and(|(major, minor)| at_least(major, minor));
        if !has(extension) && !promoted {
            missing.push(extension.to_owned());
        }
    }

    let scalar_layout = has("VK_EXT_scalar_block_layout") || at_least(1, 2);
    if !scalar_layout {
        missing.push("VK_EXT_scalar_block_layout".to_owned());
    }
    let robustness = has("VK_EXT_robustness2") || has("VK_KHR_robustness2");
    if !robustness {
        missing.push("VK_EXT_robustness2".to_owned());
    }
    let vertex_divisor = has("VK_EXT_vertex_attribute_divisor")
        || has("VK_KHR_vertex_attribute_divisor")
        || at_least(1, 4);
    if !vertex_divisor {
        missing.push("VK_EXT_vertex_attribute_divisor".to_owned());
    }
    missing
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(api: (u32, u32, u32), extensions: Vec<&str>) -> VulkanDevice {
        VulkanDevice {
            handle: vk::PhysicalDevice::null(),
            name: "Test".to_owned(),
            kind: vk::PhysicalDeviceType::DISCRETE_GPU,
            api,
            driver_version: 0,
            extensions: extensions.into_iter().map(str::to_owned).collect(),
            graphics_queue: 0,
            software: false,
        }
    }

    #[test]
    fn the_most_capable_vulkan_device_is_preferred() {
        assert!(
            device_score(vk::PhysicalDeviceType::DISCRETE_GPU)
                > device_score(vk::PhysicalDeviceType::INTEGRATED_GPU)
        );
        assert!(
            device_score(vk::PhysicalDeviceType::INTEGRATED_GPU)
                > device_score(vk::PhysicalDeviceType::VIRTUAL_GPU)
        );
        assert!(
            device_score(vk::PhysicalDeviceType::VIRTUAL_GPU)
                > device_score(vk::PhysicalDeviceType::CPU)
        );
    }

    #[test]
    fn zink_requirement_list_accepts_promoted_core_versions() {
        let complete = device(
            (1, 4, 0),
            vec![
                "VK_EXT_provoking_vertex",
                "VK_EXT_line_rasterization",
                "VK_KHR_swapchain_mutable_format",
                "VK_EXT_border_color_swizzle",
                "VK_EXT_transform_feedback",
                "VK_EXT_conditional_rendering",
                "VK_EXT_depth_clip_enable",
                "VK_EXT_custom_border_color",
                "VK_EXT_robustness2",
            ],
        );
        assert!(missing_zink_requirements(&complete).is_empty());

        let limited = device((1, 0, 0), Vec::new());
        let missing = missing_zink_requirements(&limited);
        assert!(missing.contains(&"VK_KHR_maintenance5".to_owned()));
        assert!(missing.contains(&"VK_EXT_robustness2".to_owned()));
    }
}
