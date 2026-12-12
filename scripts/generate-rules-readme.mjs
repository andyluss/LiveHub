#!/usr/bin/env node
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parse } from "yaml";

const root = resolve(fileURLToPath(new URL("..", import.meta.url)));
const rulesDir = join(root, "rules");
const registryPath = join(rulesDir, "registry.yaml");
const readmePath = join(rulesDir, "README.md");
const checkOnly = process.argv.includes("--check");
const registry = parse(readFileSync(registryPath, "utf8"));
const specsRegistry = parse(readFileSync(join(rulesDir, "L1F-functional/specs.yaml"), "utf8"));

const LAYERS = {
  L0: { dir: "L0-constitution", name: "L0 宪章层", purpose: "安全、数据、许可、审计底线" },
  L1: { dir: "L1-architecture", name: "L1 架构层", purpose: "依赖方向、schema、ViewSpec、数据所有权" },
  L1F: { dir: "L1F-functional", name: "L1F 函数式规约层", purpose: "公共纯函数契约、spec 与可执行测试映射" },
  L2: { dir: "L2-engineering", name: "L2 工程层", purpose: "质量门禁、提交、文档、依赖、规则注册表" },
  L3: { dir: "L3-product", name: "L3 产品层", purpose: "生命周期、同步、UI、搜索" },
  L4: { dir: "L4-operations", name: "L4 运营层", purpose: "发布、恢复演练、安全披露、事故" },
  L5: { dir: "L5-ai-collaboration", name: "L5 AI 协作层", purpose: "AI 证据、推送、提交表" },
};

function titleOf(rule) {
  const text = readFileSync(join(rulesDir, rule.file), "utf8");
  const match = text.match(/^title:\s*(.+)$/m);
  if (!match) throw new Error(`${rule.file}: missing title`);
  return match[1].trim();
}

const groups = {};
for (const rule of registry.rules) {
  (groups[rule.layer] ??= []).push(rule);
}

const lines = [
  "# LiveHub 规则体系中心",
  "",
  `> 状态：Accepted（${registry.updated}，规则集版本 ${registry.version}，registry schema ${registry.schema_version}）  `,
  "> 方案：[00-规则体系方案.md](00-规则体系方案.md) · 演进：[01-规则体系演进方案.md](01-规则体系演进方案.md) · 机器清单：[registry.yaml](registry.yaml)",
  "",
  "本目录是 LiveHub 的规约中心。开始任务先读本文件，再按任务类型读对应层规则；`AGENTS.md` 只保留高频入口。",
  "",
  "## 阅读顺序",
  "",
  "1. [L0 宪章](#l0-宪章层)：安全、数据、许可底线；",
  "2. [L1 架构](#l1-架构层)：依赖、schema、ViewSpec；",
  "3. [L2 工程](#l2-工程层)：测试、提交、文档、依赖；",
  "4. [L3 产品](#l3-产品层)：生命周期、同步、UI、搜索；",
  "5. [L4 运营](#l4-运营层)：发布、恢复演练、安全、事故；",
  "6. [L5 AI 协作](#l5-ai-协作层)：证据、推送、提交表。",
  "",
  "## 强制与冲突",
  "",
  "- 优先级：法律/安全义务 > L0 > Accepted ADR > L1 > L1F > L2–L5 > 任务文档 > 本地风格。",
  "- `MUST + ci` 由 CI 硬门执行；`MUST + review` 由评审清单执行；`SHOULD/MAY` 为提示/建议。",
  "- 例外写入 [waivers/](waivers/)，必须有到期日、负责人和补偿措施。",
  "- 冲突时停下来记录，不用“就近原则”静默覆盖。",
  "",
  "## 规则层",
  "",
  "| 层 | 目录 | 作用 |",
  "|---|---|---|",
  ...Object.entries(LAYERS).map(([layer, info]) => `| ${layer} | [${info.dir}](${info.dir}/) | ${info.purpose} |`),
  "",
  "## 规则族",
  "",
  "规则族用于把同一主题的子规则收在一个稳定入口下；当前文档规则族以 `R-ENG-003` 为入口。",
  "",
];
for (const parent of registry.rules.filter((rule) => !rule.family)) {
  const children = registry.rules.filter((rule) => rule.family === parent.id);
  if (!children.length) continue;
  lines.push(`- [\`${parent.id}\`](${LAYERS[parent.layer].dir}/${parent.file.split("/").at(-1)}) ${titleOf(parent)}`);
  for (const child of children) {
    lines.push(`  - [\`${child.id}\`](${LAYERS[child.layer].dir}/${child.file.split("/").at(-1)}) ${titleOf(child)}`);
  }
}
lines.push("", "## 规则索引", "");

for (const [layer, info] of Object.entries(LAYERS)) {
  lines.push(`### ${info.name}`, "", "| ID | 规则 | 强制 | 检查 |", "|---|---|---|---|");
  for (const rule of groups[layer] ?? []) {
    lines.push(`| [\`${rule.id}\`](${info.dir}/${rule.file.split("/").at(-1)}) | ${titleOf(rule)} | ${rule.strength} | ${rule.enforcement} |`);
  }
  lines.push("");
}

lines.push("## 函数式规约", "", "L1F 层的公共纯函数契约；每条 spec 映射到可执行测试，详见 [specs.yaml](L1F-functional/specs.yaml)。", "", "| Spec | 符号 | 状态 |", "|---|---|---|");
for (const spec of specsRegistry.specs) {
  lines.push(`| [\`${spec.id}\`](L1F-functional/${spec.docs}) | \`${spec.symbol}\` | ${spec.status} |`);
}
lines.push("");

lines.push(
  "## 例外与模板",
  "",
  "- [例外说明](waivers/README.md)",
  "- [规则模板](templates/rule.md)",
  "- [ADR 模板](templates/adr.md)",
  "- [任务模板](templates/task.md)",
  "- [PR 清单](templates/pr.md)",
  "- [发布清单](templates/release.md)",
  "- [事故模板](templates/incident.md)",
  "",
  "## 校验",
  "",
  "```bash",
  "node scripts/check-rules.mjs",
  "node scripts/generate-rules-readme.mjs --check",
  "```",
  "",
  "CI `rules` job 会执行同一脚本；检查 registry/frontmatter 一致性、全仓库文档链接、过期 waiver、README 是否由生成器产生，以及 `MUST+ci` 的 checks。",
  "",
  "## 变更",
  "",
  "规则变更走 PR；影响架构的变更同时补 ADR；变更记录见 [changelog.md](changelog.md)。",
  "",
);

const generated = lines.join("\n");
if (checkOnly) {
  const current = readFileSync(readmePath, "utf8");
  if (current !== generated) {
    console.error("rules/README.md is out of date; run: node scripts/generate-rules-readme.mjs");
    process.exit(1);
  }
  console.log("rules README is up to date");
} else {
  writeFileSync(readmePath, generated);
  console.log("rules/README.md generated");
}
