import test from "node:test";
import assert from "node:assert/strict";
import { summarize } from "../src/aggregate.js";

function row(overrides = {}) {
  return {
    gpu_vendor: "AMD",
    gpu_model: "Radeon RX 7800 XT",
    distro: "Fedora Linux 42",
    graphics_api: "Vulkan",
    outcome: "clean",
    launched: 1,
    error_category: "none",
    ...overrides,
  };
}

test("counts outcomes, successes and missing launches", () => {
  const overview = summarize([
    row(),
    row(),
    row({ outcome: "crashed", error_category: "process" }),
    row({ outcome: "failed", launched: 0, error_category: "download" }),
    row({ outcome: "stopped" }),
    row({ outcome: "closed_before_graphics", launched: 0 }),
  ]);
  assert.equal(overview.total, 6);
  assert.equal(overview.successful, 3);
  assert.equal(overview.crashed, 1);
  assert.equal(overview.failed, 1);
  assert.equal(overview.stopped, 1);
  assert.equal(overview.closed, 3);
  assert.equal(overview.not_launched, 2);
});

test("groups GPUs, backends and errors by frequency", () => {
  const overview = summarize([
    row(),
    row(),
    row({ gpu_vendor: "Intel", gpu_model: "Arc A770", graphics_api: "OpenGL via Zink" }),
    row({
      gpu_vendor: "Intel",
      gpu_model: "Arc A770",
      graphics_api: "OpenGL via Zink",
      outcome: "crashed",
      error_category: "graphics",
    }),
    row({ outcome: "crashed", error_category: "graphics" }),
    row({ outcome: "crashed", error_category: "graphics" }),
  ]);
  assert.equal(overview.by_gpu[0].label, "AMD Radeon RX 7800 XT");
  assert.equal(overview.by_gpu[0].total, 4);
  assert.equal(overview.by_backend[0].label, "Vulkan");
  assert.equal(overview.by_error[0].label, "Graphics");
  assert.equal(overview.by_error[0].total, 3);
  assert.equal(overview.by_error.length, 1);
});

test("does not repeat a vendor already in the model name", () => {
  const overview = summarize([
    row({ gpu_vendor: "AMD", gpu_model: "AMD Radeon RX 7800 XT" }),
    row({ gpu_vendor: "AMD", gpu_model: "AMD Radeon RX 7800 XT" }),
    row({ gpu_vendor: "AMD", gpu_model: "AMD Radeon RX 7800 XT" }),
  ]);
  assert.equal(overview.by_gpu[0].label, "AMD Radeon RX 7800 XT");
});
