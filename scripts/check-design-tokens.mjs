#!/usr/bin/env node
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative, resolve } from "node:path";

const root = resolve(import.meta.dirname, "..");
const roots = ["apps/web/src", "packages/ui/src", "apps/mobile"];
const errors = [];
const SKIP = new Set(["node_modules", "dist", ".tamagui", "target", ".git"]);
const LEGACY = [
  "bg", "bg-elevated", "panel", "panel-2", "surface", "surface-2",
  "border", "border-strong", "text", "muted", "faint", "accent",
  "accent-strong", "accent-ink", "accent-soft", "danger", "danger-bg",
  "success", "green", "red", "shadow", "shadow-soft", "radius",
  "radius-sm", "font-mono",
];
const RAW = /#[0-9a-fA-F]{3,8}\b|rgba?\(/;
const LEGACY_USE = new RegExp(
  `var\\(--(?:${LEGACY.map((name) => name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("|")})\\b`,
);

function walk(dir) {
  const out = [];
  for (const entry of readdirSync(dir)) {
    if (SKIP.has(entry)) continue;
    const path = join(dir, entry);
    if (statSync(path).isDirectory()) out.push(...walk(path));
    else out.push(path);
  }
  return out;
}

for (const relativeRoot of roots) {
  const start = join(root, relativeRoot);
  let files;
  try {
    files = walk(start);
  } catch {
    continue;
  }
  for (const file of files) {
    if (!/\.(css|ts|tsx)$/.test(file)) continue;
    const text = readFileSync(file, "utf8");
    const lines = text.split("\n");
    for (let index = 0; index < lines.length; index += 1) {
      const line = lines[index];
      // Token definitions are the only allowed place for raw color values.
      const isTokenDeclaration = /^\s*--[\w-]+\s*:/.test(line);
      if (RAW.test(line) && !isTokenDeclaration) {
        errors.push(`${relative(root, file)}:${index + 1}: raw color must be a token or --lh-*`);
      }
      if (LEGACY_USE.test(line)) {
        errors.push(`${relative(root, file)}:${index + 1}: legacy CSS variable use; use --lh-*`);
      }
    }
  }
}

if (errors.length) {
  console.error(`design token check failed (${errors.length}):`);
  for (const error of errors.slice(0, 40)) console.error(`- ${error}`);
  if (errors.length > 40) console.error(`- … ${errors.length - 40} more`);
  process.exit(1);
}
console.log("design token check passed");
