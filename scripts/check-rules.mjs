#!/usr/bin/env node
import { readFileSync, readdirSync, statSync } from "node:fs";
import { dirname, join, resolve, relative } from "node:path";
import { parse } from "yaml";

const root = resolve(import.meta.dirname, "..");
const rulesDir = join(root, "rules");
const registryPath = join(rulesDir, "registry.yaml");
const errors = [];
const warnings = [];
const today = new Date().toISOString().slice(0, 10);

const LAYER_DIR = {
  L0: "L0-constitution",
  L1: "L1-architecture",
  L1F: "L1F-functional",
  L2: "L2-engineering",
  L3: "L3-product",
  L4: "L4-operations",
  L5: "L5-ai-collaboration",
};
const STRENGTHS = new Set(["MUST", "SHOULD", "MAY"]);
const ENFORCEMENTS = new Set(["ci", "review", "advisory"]);
const STATUSES = new Set(["draft", "proposed", "accepted", "deprecated", "superseded"]);

const SKIP_DIRS = new Set([
  ".git",
  ".tmp",
  ".pnpm-store",
  ".cargo-home",
  "node_modules",
  "target",
  "dist",
  "vault",
  "test-results",
  "playwright-report",
]);

function walk(dir, { skip = SKIP_DIRS } = {}) {
  const out = [];
  for (const entry of readdirSync(dir)) {
    if (skip.has(entry)) continue;
    const path = join(dir, entry);
    if (statSync(path).isDirectory()) out.push(...walk(path, { skip }));
    else out.push(path);
  }
  return out;
}

function markdownFiles(dir) {
  return walk(dir).filter((path) => path.endsWith(".md"));
}

function frontmatter(path) {
  const text = readFileSync(path, "utf8");
  const match = text.match(/^---\n([\s\S]*?)\n---\n/);
  if (!match) return { data: null, text };
  try {
    return { data: parse(match[1]), text };
  } catch (error) {
    errors.push(`${relative(root, path)}: invalid frontmatter YAML (${error.message})`);
    return { data: null, text };
  }
}

function checkDate(label, value, file) {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(value ?? "")) {
    errors.push(`${relative(root, file)}: ${label} must be YYYY-MM-DD`);
    return;
  }
  if (value < today) {
    errors.push(`${relative(root, file)}: ${label} ${value} is in the past`);
  }
}

if (!statSync(registryPath).isFile()) {
  console.error("rules/registry.yaml is missing");
  process.exit(1);
}

let registry;
try {
  registry = parse(readFileSync(registryPath, "utf8"));
} catch (error) {
  console.error(`rules/registry.yaml: invalid YAML (${error.message})`);
  process.exit(1);
}

if (!registry || typeof registry !== "object") errors.push("registry must be an object");
if (!/^\d+\.\d+\.\d+$/.test(registry.version ?? "")) errors.push("registry.version must be semver");
if (!Number.isInteger(registry.schema_version) || registry.schema_version < 1) {
  errors.push("registry.schema_version must be a positive integer");
}
if (!/^\d{4}-\d{2}-\d{2}$/.test(registry.updated ?? "")) errors.push("registry.updated must be YYYY-MM-DD");
if (!Array.isArray(registry.rules)) errors.push("registry.rules must be an array");

const byId = new Map();
for (const rule of registry.rules ?? []) {
  if (!rule.id) {
    errors.push("registry entry missing id");
    continue;
  }
  if (byId.has(rule.id)) errors.push(`duplicate rule id: ${rule.id}`);
  byId.set(rule.id, rule);
  if (!rule.file) errors.push(`${rule.id}: missing file`);
  if (!LAYER_DIR[rule.layer]) errors.push(`${rule.id}: invalid layer ${rule.layer}`);
  if (!STRENGTHS.has(rule.strength)) errors.push(`${rule.id}: invalid strength ${rule.strength}`);
  if (!ENFORCEMENTS.has(rule.enforcement)) errors.push(`${rule.id}: invalid enforcement ${rule.enforcement}`);
  if (!STATUSES.has(rule.status)) errors.push(`${rule.id}: invalid status ${rule.status}`);
  if (rule.family) {
    if (rule.family === rule.id) errors.push(`${rule.id}: family cannot reference itself`);
    else if (!(registry.rules ?? []).some((candidate) => candidate.id === rule.family)) {
      errors.push(`${rule.id}: family ${rule.family} not found`);
    } else if ((registry.rules ?? []).find((candidate) => candidate.id === rule.family)?.family) {
      errors.push(`${rule.id}: family nesting is not allowed (${rule.family} is itself a child)`);
    }
  }
  if (rule.strength === "MUST" && rule.enforcement === "ci" && (!Array.isArray(rule.checks) || rule.checks.length === 0)) {
    errors.push(`${rule.id}: MUST+ci requires checks`);
  }
  if (!rule.file) continue;
  const file = join(rulesDir, rule.file);
  try {
    statSync(file);
  } catch {
    errors.push(`${rule.id}: rule file does not exist: ${rule.file}`);
    continue;
  }
  if (!relative(rulesDir, file).startsWith(`${LAYER_DIR[rule.layer]}/`)) {
    errors.push(`${rule.id}: file must live under ${LAYER_DIR[rule.layer]}/`);
  }
  if (!rule.file.split("/").at(-1)?.startsWith(`${rule.id}-`)) {
    errors.push(`${rule.id}: filename must start with ${rule.id}-`);
  }
  const { data } = frontmatter(file);
  if (!data) {
    errors.push(`${rule.id}: missing or invalid frontmatter`);
    continue;
  }
  for (const key of ["id", "title", "status", "layer", "strength", "enforcement", "owner", "since", "review_by"]) {
    if (!data[key]) errors.push(`${rule.id}: frontmatter missing ${key}`);
  }
  for (const key of ["id", "status", "layer", "strength", "enforcement", "owner", "review_by", "family"]) {
    if (data[key] && data[key] !== rule[key]) {
      errors.push(`${rule.id}: registry ${key}=${rule[key]} != frontmatter ${data[key]}`);
    }
  }
  checkDate("review_by", data.review_by ?? rule.review_by, file);
  for (const link of data.related ?? []) {
    if (/^(https?:|#)/.test(link)) continue;
    const target = resolve(dirname(file), link);
    try {
      statSync(target);
    } catch {
      errors.push(`${rule.id}: related link does not exist: ${link}`);
    }
  }
}

// Check every rule file has a registry entry.
for (const file of walk(rulesDir).filter((path) => path.endsWith(".md"))) {
  const { data } = frontmatter(file);
  if (file.includes(`${LAYER_DIR.L0}/`) || file.includes(`${LAYER_DIR.L1}/`) || file.includes(`${LAYER_DIR.L2}/`) || file.includes(`${LAYER_DIR.L3}/`) || file.includes(`${LAYER_DIR.L4}/`) || file.includes(`${LAYER_DIR.L5}/`)) {
    if (!data?.id) errors.push(`${relative(root, file)}: missing rule frontmatter id`);
    else if (!byId.has(data.id)) errors.push(`${relative(root, file)}: ${data.id} missing from registry`);
  }
}

// Whole-repository markdown link check. External/anchors are skipped.
const allMarkdown = markdownFiles(root);
const linkPattern = /\[[^\]]*\]\(([^)]+)\)/g;
for (const file of allMarkdown) {
  const text = readFileSync(file, "utf8");
  let match;
  while ((match = linkPattern.exec(text))) {
    const target = match[1].trim().replace(/^<|>$/g, "");
    if (/^(https?:|mailto:|#|\/)/.test(target)) continue;
    const clean = target.split("#")[0].split("?")[0];
    if (!clean) continue;
    try {
      statSync(resolve(dirname(file), clean));
    } catch {
      errors.push(`${relative(root, file)}: link does not exist: ${target}`);
    }
  }
}

// Expired waivers are hard failures; each waiver must reference a known rule.
const waiverDir = join(rulesDir, "waivers");
for (const file of walk(waiverDir).filter((path) => path.endsWith(".md") && !path.endsWith("README.md"))) {
  const { data } = frontmatter(file);
  if (!data?.id) {
    errors.push(`${relative(root, file)}: waiver missing frontmatter`);
    continue;
  }
  if (!/^W-\d{3,}$/.test(data.id)) errors.push(`${relative(root, file)}: invalid waiver id ${data.id}`);
  if (data.rule && !byId.has(data.rule)) errors.push(`${relative(root, file)}: unknown rule ${data.rule}`);
  checkDate("expires", data.expires, file);
}

if (warnings.length) for (const warning of warnings) console.warn(`warning: ${warning}`);
if (errors.length) {
  console.error(`rules check failed (${errors.length}):`);
  for (const error of errors) console.error(`- ${error}`);
  process.exit(1);
}
console.log(`rules check passed: ${byId.size} rules, ${allMarkdown.length} markdown files`);
