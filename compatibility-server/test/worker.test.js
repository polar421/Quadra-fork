import test from "node:test";
import assert from "node:assert/strict";
import worker from "../src/index.js";

class FakeDb {
  constructor(rows = []) {
    this.rows = rows;
    this.inserts = [];
  }

  prepare(sql) {
    const db = this;
    return {
      values: [],
      bind(...values) {
        this.values = values;
        return this;
      },
      async run() {
        db.inserts.push({ sql, values: this.values });
        return { success: true };
      },
      async all() {
        return { results: db.rows };
      },
    };
  }
}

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

function request(path, init) {
  return new Request(`https://compatibility.example${path}`, init);
}

test("health check answers", async () => {
  const response = await worker.fetch(request("/"), { DB: new FakeDb() });
  assert.equal(response.status, 200);
  assert.deepEqual(await response.json(), { ok: true });
});

test("stores one validated report and returns no body", async () => {
  const db = new FakeDb();
  const response = await worker.fetch(
    request("/v1/reports", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(report()),
    }),
    { DB: db },
  );
  assert.equal(response.status, 204);
  assert.equal(db.inserts.length, 1);
  assert.equal(db.inserts[0].values.length, 27);
  assert.equal(db.inserts[0].values[10], "AMD");
});

test("rejects invalid reports and wrong media types", async () => {
  const db = new FakeDb();
  const invalid = await worker.fetch(
    request("/v1/reports", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(report({ outcome: "exploded" })),
    }),
    { DB: db },
  );
  assert.equal(invalid.status, 400);
  assert.equal(db.inserts.length, 0);

  const wrongType = await worker.fetch(
    request("/v1/reports", { method: "POST", body: "{}" }),
    { DB: db },
  );
  assert.equal(wrongType.status, 415);
});

test("aggregates the overview from stored rows", async () => {
  const db = new FakeDb([
    {
      gpu_vendor: "AMD",
      gpu_model: "Radeon RX 7800 XT",
      distro: "Fedora Linux 42",
      graphics_api: "Vulkan",
      outcome: "clean",
      launched: 1,
      error_category: "none",
    },
    {
      gpu_vendor: "Intel",
      gpu_model: "Arc A770",
      distro: "Arch Linux",
      graphics_api: "OpenGL via Zink",
      outcome: "crashed",
      launched: 1,
      error_category: "graphics",
    },
    {
      gpu_vendor: "Intel",
      gpu_model: "Arc A770",
      distro: "Arch Linux",
      graphics_api: "OpenGL via Zink",
      outcome: "crashed",
      launched: 1,
      error_category: "graphics",
    },
    {
      gpu_vendor: "Intel",
      gpu_model: "Arc A770",
      distro: "Arch Linux",
      graphics_api: "OpenGL via Zink",
      outcome: "crashed",
      launched: 1,
      error_category: "graphics",
    },
  ]);
  const response = await worker.fetch(request("/v1/overview"), { DB: db });
  assert.equal(response.status, 200);
  const overview = await response.json();
  assert.equal(overview.total, 4);
  assert.equal(overview.successful, 1);
  assert.equal(overview.crashed, 3);
  assert.equal(overview.by_error[0].label, "Graphics");
});

test("unknown routes and wrong methods do not write", async () => {
  const db = new FakeDb();
  assert.equal((await worker.fetch(request("/missing"), { DB: db })).status, 404);
  assert.equal(
    (await worker.fetch(request("/v1/reports", { method: "GET" }), { DB: db })).status,
    405,
  );
  assert.equal(db.inserts.length, 0);
});
