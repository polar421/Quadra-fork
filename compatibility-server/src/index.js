import { MAX_BODY_BYTES, InvalidReport, validateReport } from "./report.js";
import { summarize } from "./aggregate.js";

const REPORT_COLUMNS = [
  "gpu_vendor",
  "gpu_model",
  "distro",
  "graphics_api",
  "outcome",
  "launched",
  "error_category",
];

const INSERT_REPORT = `
  INSERT INTO reports (
    received_on, schema, collected_on, quadra_version, rosemary_version,
    client, distro, kernel, desktop, session,
    gpu_vendor, gpu_model, gpu_driver, gpu_driver_version, vulkan_version,
    graphics_api, requested_graphics_api, vulkan, zink, vr,
    roblox_version, runner, flatpak, launched, outcome, error_category,
    session_length
  ) VALUES (
    ?, ?, ?, ?, ?,
    ?, ?, ?, ?, ?,
    ?, ?, ?, ?, ?,
    ?, ?, ?, ?, ?,
    ?, ?, ?, ?, ?, ?, ?
  )
`;

function json(body, init = {}) {
  return new Response(JSON.stringify(body), {
    ...init,
    headers: {
      "content-type": "application/json; charset=utf-8",
      "cache-control": "no-store",
      ...init.headers,
    },
  });
}

function error(status, message) {
  return json({ error: message }, { status });
}

async function intake(request, env) {
  const contentType = request.headers.get("content-type") ?? "";
  if (!contentType.toLowerCase().includes("application/json")) {
    return error(415, "Use application/json.");
  }
  const declaredLength = Number(request.headers.get("content-length") ?? "0");
  if (declaredLength > MAX_BODY_BYTES) {
    return error(413, "The report is too large.");
  }

  const body = await request.text();
  if (new TextEncoder().encode(body).byteLength > MAX_BODY_BYTES) {
    return error(413, "The report is too large.");
  }

  let input;
  try {
    input = JSON.parse(body);
  } catch {
    return error(400, "The body is not valid JSON.");
  }

  let report;
  try {
    report = validateReport(input);
  } catch (validationError) {
    if (validationError instanceof InvalidReport) {
      return error(400, validationError.message);
    }
    throw validationError;
  }

  const receivedOn = new Date().toISOString().slice(0, 10);
  await env.DB.prepare(INSERT_REPORT)
    .bind(
      receivedOn,
      report.schema,
      report.collected_on,
      report.quadra_version,
      report.rosemary_version,
      report.client,
      report.distro,
      report.kernel,
      report.desktop,
      report.session,
      report.gpu_vendor,
      report.gpu_model,
      report.gpu_driver,
      report.gpu_driver_version,
      report.vulkan_version,
      report.graphics_api,
      report.requested_graphics_api,
      report.vulkan ? 1 : 0,
      report.zink ? 1 : 0,
      report.vr ? 1 : 0,
      report.roblox_version,
      report.runner,
      report.flatpak ? 1 : 0,
      report.launched ? 1 : 0,
      report.outcome,
      report.error_category,
      report.session_length,
    )
    .run();

  return new Response(null, {
    status: 204,
    headers: { "cache-control": "no-store" },
  });
}

async function overview(env) {
  const { results } = await env.DB.prepare(
    `SELECT ${REPORT_COLUMNS.join(", ")} FROM reports`,
  ).all();
  const summary = summarize(results ?? []);
  return json(summary, {
    headers: { "cache-control": "public, max-age=300" },
  });
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (url.pathname === "/" && request.method === "GET") {
      return json({ ok: true });
    }
    if (url.pathname === "/v1/reports" && request.method === "POST") {
      return intake(request, env);
    }
    if (url.pathname === "/v1/overview" && request.method === "GET") {
      return overview(env);
    }
    if (url.pathname === "/v1/reports" || url.pathname === "/v1/overview") {
      return new Response("Method not allowed", {
        status: 405,
        headers: {
          allow:
            url.pathname === "/v1/reports" ? "POST" : "GET",
        },
      });
    }
    return error(404, "Not found.");
  },
};
