import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { validateReport } from "../src/report.js";

const fixture = JSON.parse(
  readFileSync(new URL("./fixtures/report.json", import.meta.url), "utf8"),
);

test("accepts the shared Rust report fixture", () => {
  const report = validateReport(fixture);
  assert.equal(report.client, "roblox");
  assert.equal(report.gpu_vendor, "Unknown");
  assert.equal(report.gpu_driver, "Unknown");
  assert.equal(report.outcome, "closed_before_graphics");
});
