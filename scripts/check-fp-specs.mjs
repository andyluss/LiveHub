#!/usr/bin/env node
import { readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { parse } from "yaml";

const root = resolve(import.meta.dirname, "..");
const specsPath = join(root, "rules/L1F-functional/specs.yaml");
const registryPath = join(root, "rules/registry.yaml");
const errors = [];
const today = new Date().toISOString().slice(0, 10);
const specsRegistry = parse(readFileSync(specsPath, "utf8"));
const rulesRegistry = parse(readFileSync(registryPath, "utf8"));

if (!Number.isInteger(specsRegistry.version) && !/^\d+\.\d+\.\d+$/.test(specsRegistry.version ?? "")) {
  errors.push("specs.version must be semver");
}
if (!Array.isArray(specsRegistry.specs) || specsRegistry.specs.length === 0) {
  errors.push("specs.specs must be a non-empty array");
}

const parent = (rulesRegistry.rules ?? []).find((rule) => rule.id === "R-FP-001");
if (!parent) errors.push("rules/registry.yaml is missing R-FP-001");
else if (parent.layer !== "L1F") errors.push("R-FP-001 must live in layer L1F");

const ids = new Set();
for (const spec of specsRegistry.specs ?? []) {
  if (!spec.id) {
    errors.push("spec missing id");
    continue;
  }
  if (ids.has(spec.id)) errors.push(`duplicate spec id: ${spec.id}`);
  ids.add(spec.id);
  if (!/^FS-[A-Z]+-\d{3,}$/.test(spec.id)) errors.push(`${spec.id}: invalid FS id`);
  for (const key of ["title", "symbol", "source", "source_pattern", "docs", "status", "owner", "review_by", "tests"]) {
    if (!spec[key]) errors.push(`${spec.id}: missing ${key}`);
  }
  if (spec.status !== "active") errors.push(`${spec.id}: status must be active for coverage`);
  if (!/^\d{4}-\d{2}-\d{2}$/.test(spec.review_by ?? "")) errors.push(`${spec.id}: review_by must be YYYY-MM-DD`);
  else if (spec.review_by < today) errors.push(`${spec.id}: review_by is in the past`);
  const source = join(root, spec.source ?? "");
  try {
    statSync(source);
  } catch {
    errors.push(`${spec.id}: source not found: ${spec.source}`);
    continue;
  }
  const sourceText = readFileSync(source, "utf8");
  if (!sourceText.includes(spec.source_pattern)) {
    errors.push(`${spec.id}: source_pattern not found in ${spec.source}: ${spec.source_pattern}`);
  }
  const docs = join(root, "rules/L1F-functional", spec.docs ?? "");
  try {
    statSync(docs);
  } catch {
    errors.push(`${spec.id}: docs not found: ${spec.docs}`);
  }
  if (!Array.isArray(spec.tests) || spec.tests.length === 0) {
    errors.push(`${spec.id}: tests must be non-empty`);
    continue;
  }
  for (const test of spec.tests) {
    const [file, name, ...rest] = test.split("::");
    if (!file || !name || rest.length) {
      errors.push(`${spec.id}: invalid test ref ${test}`);
      continue;
    }
    let text;
    try {
      text = readFileSync(join(root, file), "utf8");
    } catch {
      errors.push(`${spec.id}: test file not found: ${file}`);
      continue;
    }
    if (!new RegExp(`fn\\s+${name}\\b`).test(text)) {
      errors.push(`${spec.id}: test function not found: ${file}::${name}`);
    }
  }
}

if (errors.length) {
  console.error(`functional spec check failed (${errors.length}):`);
  for (const error of errors) console.error(`- ${error}`);
  process.exit(1);
}
console.log(`functional specs check passed: ${ids.size} specs`);
