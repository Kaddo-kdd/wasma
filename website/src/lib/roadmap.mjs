import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { parse } from "yaml";

// Astro bundles server modules into dist before prerendering; import.meta.url moves.
// All package scripts run with website/ as cwd, including the hosting build.
export const deliveryRoot = resolve(process.cwd(), "../knowledge/delivery");
export const initiativeRoot = join(deliveryRoot, "initiatives");
export const epicRoot = join(deliveryRoot, "epics");
export const statusLabels = {
  completed: "Completado",
  "in-progress": "En curso",
  draft: "Propuesto",
  candidate: "Planeado",
  planned: "Planeado",
  ready: "Preparado",
  blocked: "Bloqueado",
  deferred: "Diferido",
  cancelled: "Cancelado",
};

function parseScalarFrontmatter(text, name, allowedKeys) {
  const front = text.match(/^---\r?\n([\s\S]*?)\r?\n---/);
  if (!front) throw new Error(`Missing frontmatter: ${name}`);
  const pattern = new RegExp(`^(${allowedKeys.join("|")}):`);
  const fields = front[1].split(/\r?\n/).filter((line) => pattern.test(line));
  return parse(fields.join("\n")) ?? {};
}

export function readRoadmap(root = initiativeRoot) {
  const rows = readdirSync(root)
    .filter((name) => /^INI-00[1-8]-.*\.md$/.test(name))
    .map((name) => {
      const text = readFileSync(join(root, name), "utf8");
      // Only the four public scalar fields are part of this projection. Historical
      // candidate notes contain free-form colons and are neither parsed nor exposed.
      const data = parseScalarFrontmatter(text, name, [
        "id",
        "title",
        "status",
        "roadmap_block",
      ]);
      if (typeof data.id !== "string" || typeof data.title !== "string")
        throw new Error(`Missing public fields: ${name}`);
      if (!Object.hasOwn(statusLabels, data.status))
        throw new Error(`Unknown status: ${name}: ${data.status}`);
      if (!/^RM-0[1-8]$/.test(data.roadmap_block))
        throw new Error(`Invalid roadmap block: ${name}`);
      return {
        id: data.id,
        block: data.roadmap_block,
        title: data.title.replace(/^RM-\d+\s*[—-]\s*/, ""),
        status: data.status,
        label: statusLabels[data.status],
        source: `https://github.com/Kaddo-kdd/wasma/blob/main/knowledge/delivery/initiatives/${name}`,
      };
    })
    .sort((a, b) => a.block.localeCompare(b.block));
  if (rows.length !== 8 || new Set(rows.map((row) => row.block)).size !== 8)
    throw new Error("Expected eight unique roadmap blocks");
  return rows;
}

export function readActiveRoadmap(root = deliveryRoot) {
  const epicsDir = join(root, "epics");
  const inisDir = join(root, "initiatives");

  const initiativesByEpic = new Map();
  for (const name of readdirSync(inisDir).filter((n) =>
    /^INI-0(1\d|2\d)-.*\.md$/.test(n),
  )) {
    const text = readFileSync(join(inisDir, name), "utf8");
    const data = parseScalarFrontmatter(text, name, [
      "id",
      "title",
      "status",
      "epic",
    ]);
    if (
      typeof data.id !== "string" ||
      typeof data.title !== "string" ||
      typeof data.epic !== "string"
    )
      throw new Error(`Missing public initiative fields: ${name}`);
    if (!Object.hasOwn(statusLabels, data.status))
      throw new Error(`Unknown status: ${name}: ${data.status}`);
    const list = initiativesByEpic.get(data.epic) ?? [];
    list.push({
      id: data.id,
      title: data.title,
      status: data.status,
      label: statusLabels[data.status],
      source: `https://github.com/Kaddo-kdd/wasma/blob/main/knowledge/delivery/initiatives/${name}`,
    });
    initiativesByEpic.set(data.epic, list);
  }

  for (const list of initiativesByEpic.values()) {
    list.sort((a, b) => a.id.localeCompare(b.id));
  }

  const milestones = readdirSync(epicsDir)
    .filter((name) => /^EP-01[0-4]-.*\.md$/.test(name))
    .map((name) => {
      const text = readFileSync(join(epicsDir, name), "utf8");
      const data = parseScalarFrontmatter(text, name, [
        "id",
        "title",
        "status",
        "plan",
        "milestone",
      ]);
      if (
        typeof data.id !== "string" ||
        typeof data.title !== "string" ||
        typeof data.milestone !== "string"
      )
        throw new Error(`Missing public epic fields: ${name}`);
      if (!Object.hasOwn(statusLabels, data.status))
        throw new Error(`Unknown status: ${name}: ${data.status}`);
      if (data.plan !== "PLAN-002")
        throw new Error(`Unexpected plan for active epic: ${name}: ${data.plan}`);
      if (!/^M[1-5]$/.test(data.milestone))
        throw new Error(`Invalid milestone: ${name}: ${data.milestone}`);
      return {
        id: data.id,
        milestone: data.milestone,
        title: data.title,
        status: data.status,
        label: statusLabels[data.status],
        source: `https://github.com/Kaddo-kdd/wasma/blob/main/knowledge/delivery/epics/${name}`,
        initiatives: initiativesByEpic.get(data.id) ?? [],
      };
    })
    .sort((a, b) => a.milestone.localeCompare(b.milestone));

  if (
    milestones.length !== 5 ||
    new Set(milestones.map((m) => m.milestone)).size !== 5
  )
    throw new Error("Expected five unique active PLAN-002 milestones");

  return milestones;
}

export function readPlan003Roadmap(root = deliveryRoot) {
  const epicsDir = join(root, "epics");
  const inisDir = join(root, "initiatives");

  const initiativesByEpic = new Map();
  for (const name of readdirSync(inisDir).filter((n) =>
    /^INI-0(3\d|4\d|5[0-2])-.*\.md$/.test(n),
  )) {
    const text = readFileSync(join(inisDir, name), "utf8");
    const data = parseScalarFrontmatter(text, name, [
      "id",
      "title",
      "status",
      "epic",
    ]);
    if (
      typeof data.id !== "string" ||
      typeof data.title !== "string" ||
      typeof data.epic !== "string"
    )
      continue;
    if (!Object.hasOwn(statusLabels, data.status)) continue;
    const list = initiativesByEpic.get(data.epic) ?? [];
    list.push({
      id: data.id,
      title: data.title,
      status: data.status,
      label: statusLabels[data.status],
      source: `https://github.com/Kaddo-kdd/wasma/blob/main/knowledge/delivery/initiatives/${name}`,
    });
    initiativesByEpic.set(data.epic, list);
  }

  for (const list of initiativesByEpic.values()) {
    list.sort((a, b) => a.id.localeCompare(b.id));
  }

  return readdirSync(epicsDir)
    .filter((name) => /^EP-0(1[5-9]|2[0-2])-.*\.md$/.test(name))
    .map((name) => {
      const text = readFileSync(join(epicsDir, name), "utf8");
      const data = parseScalarFrontmatter(text, name, [
        "id",
        "title",
        "status",
        "plan",
        "milestone",
      ]);
      return {
        id: data.id,
        milestone: data.milestone,
        title: data.title,
        status: data.status,
        label: statusLabels[data.status] ?? data.status,
        source: `https://github.com/Kaddo-kdd/wasma/blob/main/knowledge/delivery/epics/${name}`,
        initiatives: initiativesByEpic.get(data.id) ?? [],
      };
    })
    .sort((a, b) => a.id.localeCompare(b.id));
}
