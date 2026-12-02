const GROUP_LIMIT = 50;
const MIN_GROUP_SIZE = 3;

const ERROR_LABELS = {
  graphics: "Graphics",
  startup: "Startup",
  download: "Download",
  prefix: "Prefix",
  mods: "Mods",
  vr: "VR",
  process: "Process",
  unknown: "Unknown",
};

function addGroup(groups, label, successful) {
  const key = label.toLocaleLowerCase("en");
  const group = groups.get(key) ?? { label, total: 0, successful: 0 };
  group.total += 1;
  if (successful) {
    group.successful += 1;
  }
  groups.set(key, group);
}

function sortedGroups(groups) {
  return [...groups.values()]
    .filter((group) => group.total >= MIN_GROUP_SIZE)
    .sort((left, right) => {
      const byCount = right.total - left.total;
      return byCount === 0 ? left.label.localeCompare(right.label) : byCount;
    })
    .slice(0, GROUP_LIMIT);
}

function gpuLabel(row) {
  const vendor = String(row.gpu_vendor ?? "").trim();
  const model = String(row.gpu_model ?? "").trim();
  if (!vendor && !model) {
    return "Unknown GPU";
  }
  if (!vendor) {
    return model;
  }
  if (!model) {
    return vendor;
  }
  return model.toLocaleLowerCase("en").startsWith(vendor.toLocaleLowerCase("en"))
    ? model
    : `${vendor} ${model}`;
}

export function summarize(rows) {
  const overview = {
    total: 0,
    successful: 0,
    crashed: 0,
    failed: 0,
    stopped: 0,
    closed: 0,
    not_launched: 0,
    by_gpu: [],
    by_backend: [],
    by_distro: [],
    by_error: [],
  };
  const gpus = new Map();
  const backends = new Map();
  const distros = new Map();
  const errors = new Map();

  for (const row of rows) {
    const launched = Number(row.launched) === 1;
    const outcome = String(row.outcome ?? "");
    const successful = launched && outcome !== "crashed";
    overview.total += 1;
    if (successful) {
      overview.successful += 1;
    }
    if (outcome === "crashed") {
      overview.crashed += 1;
    } else if (outcome === "failed") {
      overview.failed += 1;
    } else if (outcome === "stopped") {
      overview.stopped += 1;
    } else if (outcome === "clean" || outcome === "closed_before_graphics") {
      overview.closed += 1;
    }
    if (!launched) {
      overview.not_launched += 1;
    }

    const category = String(row.error_category ?? "none");
    if (category !== "none") {
      addGroup(errors, ERROR_LABELS[category] ?? category, false);
    }
    addGroup(gpus, gpuLabel(row), successful);
    addGroup(backends, String(row.graphics_api ?? "Unknown"), successful);
    addGroup(distros, String(row.distro ?? "Unknown"), successful);
  }

  overview.by_gpu = sortedGroups(gpus);
  overview.by_backend = sortedGroups(backends);
  overview.by_distro = sortedGroups(distros);
  overview.by_error = sortedGroups(errors);
  return overview;
}
