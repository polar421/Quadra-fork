import test from "node:test";
import assert from "node:assert/strict";
import { InvalidReport, validateReport } from "../src/report.js";

function report(overrides = {}) {
  return {
    schema: 1,
    collected_on: "2026-12-01",
    quadra_version: "0.52.0",
    rosemary_version: "0.5.0",
    client: "roblox",
    distro: "Fedora Linux 42",
    kernel: "6.15.4",
    desktop: "KDE",
    session: "wayland",
    gpu_vendor: "AMD",
    gpu_model: "Radeon RX 7800 XT",
    gpu_driver: "amdgpu",
    gpu_driver_version: "6.15.4",
    vulkan_version: "1.4.313",
    graphics_api: "Vulkan",
    requested_graphics_api: "Automatic",
    vulkan: true,
    zink: false,
    vr: false,
    roblox_version: "0.700.0",
    runner: "quadra",
    flatpak: false,
    launched: true,
    outcome: "clean",
    error_category: "none",
    session_length: "medium",
    ...overrides,
  };
}

test("accepts and trims a normal report", () => {
  const validated = validateReport(report({ distro: "  Fedora Linux 42\n" }));
  assert.equal(validated.distro, "Fedora Linux 42");
  assert.equal(validated.schema, 1);
});

test("drops unknown fields instead of storing them", () => {
  const validated = validateReport(report({ username: "someone", path: "/home/someone" }));
  assert.equal("username" in validated, false);
  assert.equal("path" in validated, false);
});

test("accepts unknown software-rendering hardware", () => {
  const validated = validateReport(
    report({ gpu_vendor: "", gpu_model: "", gpu_driver: "", gpu_driver_version: "" }),
  );
  assert.equal(validated.gpu_vendor, "Unknown");
  assert.equal(validated.gpu_driver, "Unknown");
});

test("rejects the wrong schema and unknown enum values", () => {
  assert.throws(() => validateReport(report({ schema: 2 })), InvalidReport);
  assert.throws(() => validateReport(report({ outcome: "exploded" })), InvalidReport);
  assert.throws(() => validateReport(report({ error_category: "secret" })), InvalidReport);
});

test("rejects missing booleans and invalid dates", () => {
  const missing = report();
  delete missing.launched;
  assert.throws(() => validateReport(missing), InvalidReport);
  assert.throws(() => validateReport(report({ collected_on: "2026-99-99" })), InvalidReport);
});
