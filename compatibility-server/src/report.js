export const MAX_BODY_BYTES = 16 * 1024;

export const OUTCOMES = new Set([
  "clean",
  "crashed",
  "stopped",
  "failed",
  "closed_before_graphics",
]);

export const ERROR_CATEGORIES = new Set([
  "none",
  "graphics",
  "startup",
  "download",
  "prefix",
  "mods",
  "vr",
  "process",
  "unknown",
]);

export const SESSION_LENGTHS = new Set([
  "brief",
  "short",
  "medium",
  "long",
  "very_long",
]);

const CLIENTS = new Set(["roblox", "studio", "player"]);
const RUNNERS = new Set(["quadra", "butter", "sober", "vinegar", "custom"]);

const TEXT_FIELDS = {
  collected_on: 10,
  quadra_version: 40,
  rosemary_version: 40,
  client: 16,
  distro: 80,
  kernel: 80,
  desktop: 80,
  session: 24,
  gpu_vendor: 40,
  gpu_model: 80,
  gpu_driver: 40,
  gpu_driver_version: 40,
  vulkan_version: 40,
  graphics_api: 40,
  requested_graphics_api: 40,
  roblox_version: 40,
  runner: 16,
  outcome: 32,
  error_category: 32,
  session_length: 16,
};

const BOOLEAN_FIELDS = ["vulkan", "zink", "vr", "flatpak", "launched"];

export class InvalidReport extends Error {
  constructor(message) {
    super(message);
    this.name = "InvalidReport";
  }
}

function isRecord(value) {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function clean(value, limit) {
  const cleaned = String(value)
    .trim()
    .replace(/[\u0000-\u001f\u007f]/g, "")
    .slice(0, limit)
    .trim();
  if (cleaned.length === 0) {
    throw new InvalidReport("A required text field is empty.");
  }
  return cleaned;
}

function text(report, key) {
  const value = report[key];
  if (typeof value !== "string") {
    throw new InvalidReport(`${key} must be a string.`);
  }
  return clean(value, TEXT_FIELDS[key]);
}

function optionalText(report, key) {
  const value = report[key];
  if (typeof value !== "string") {
    throw new InvalidReport(`${key} must be a string.`);
  }
  return value
    .trim()
    .replace(/[\u0000-\u001f\u007f]/g, "")
    .slice(0, TEXT_FIELDS[key])
    .trim();
}

function boolean(report, key) {
  if (typeof report[key] !== "boolean") {
    throw new InvalidReport(`${key} must be a boolean.`);
  }
  return report[key];
}

function oneOf(report, key, allowed) {
  const value = text(report, key);
  if (!allowed.has(value)) {
    throw new InvalidReport(`${key} is not a known value.`);
  }
  return value;
}

export function validateReport(input) {
  if (!isRecord(input)) {
    throw new InvalidReport("The report must be a JSON object.");
  }
  if (input.schema !== 1) {
    throw new InvalidReport("Only schema 1 is accepted.");
  }

  const report = {
    schema: 1,
    collected_on: text(input, "collected_on"),
    quadra_version: text(input, "quadra_version"),
    rosemary_version: optionalText(input, "rosemary_version"),
    client: oneOf(input, "client", CLIENTS),
    distro: text(input, "distro"),
    kernel: text(input, "kernel"),
    desktop: text(input, "desktop"),
    session: text(input, "session"),
    gpu_vendor: optionalText(input, "gpu_vendor") || "Unknown",
    gpu_model: optionalText(input, "gpu_model"),
    gpu_driver: optionalText(input, "gpu_driver") || "Unknown",
    gpu_driver_version: optionalText(input, "gpu_driver_version"),
    vulkan_version: optionalText(input, "vulkan_version"),
    graphics_api: text(input, "graphics_api"),
    requested_graphics_api: text(input, "requested_graphics_api"),
    vulkan: boolean(input, "vulkan"),
    zink: boolean(input, "zink"),
    vr: boolean(input, "vr"),
    roblox_version: optionalText(input, "roblox_version"),
    runner: oneOf(input, "runner", RUNNERS),
    flatpak: boolean(input, "flatpak"),
    launched: boolean(input, "launched"),
    outcome: oneOf(input, "outcome", OUTCOMES),
    error_category: oneOf(input, "error_category", ERROR_CATEGORIES),
    session_length: oneOf(input, "session_length", SESSION_LENGTHS),
  };

  for (const key of BOOLEAN_FIELDS) {
    if (!(key in report)) {
      throw new InvalidReport(`${key} is required.`);
    }
  }

  if (!/^\d{4}-\d{2}-\d{2}$/.test(report.collected_on)) {
    throw new InvalidReport("collected_on must be a date.");
  }
  const collected = new Date(`${report.collected_on}T00:00:00Z`);
  if (
    Number.isNaN(collected.getTime()) ||
    collected.toISOString().slice(0, 10) !== report.collected_on
  ) {
    throw new InvalidReport("collected_on is not a valid date.");
  }

  return report;
}
