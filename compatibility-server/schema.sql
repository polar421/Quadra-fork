CREATE TABLE IF NOT EXISTS reports (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    received_on TEXT NOT NULL,
    schema INTEGER NOT NULL,
    collected_on TEXT NOT NULL,
    quadra_version TEXT NOT NULL,
    rosemary_version TEXT NOT NULL,
    client TEXT NOT NULL,
    distro TEXT NOT NULL,
    kernel TEXT NOT NULL,
    desktop TEXT NOT NULL,
    session TEXT NOT NULL,
    gpu_vendor TEXT NOT NULL,
    gpu_model TEXT NOT NULL,
    gpu_driver TEXT NOT NULL,
    gpu_driver_version TEXT NOT NULL,
    vulkan_version TEXT NOT NULL,
    graphics_api TEXT NOT NULL,
    requested_graphics_api TEXT NOT NULL,
    vulkan INTEGER NOT NULL,
    zink INTEGER NOT NULL,
    vr INTEGER NOT NULL,
    roblox_version TEXT NOT NULL,
    runner TEXT NOT NULL,
    flatpak INTEGER NOT NULL,
    launched INTEGER NOT NULL,
    outcome TEXT NOT NULL,
    error_category TEXT NOT NULL,
    session_length TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS reports_received_on ON reports (received_on);
CREATE INDEX IF NOT EXISTS reports_gpu ON reports (gpu_vendor, gpu_model);
CREATE INDEX IF NOT EXISTS reports_backend ON reports (graphics_api);
