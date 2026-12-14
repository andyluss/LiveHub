import type { BlockDocument, StructuredBlock } from "./api";

export type BlockKind =
  | "paragraph"
  | "heading1"
  | "heading2"
  | "quote"
  | "bullet"
  | "code"
  | "table"
  | "image"
  | "attachment"
  | "callout";

export type Block = {
  kind: BlockKind;
  text: string;
  data?: StructuredBlock["data"];
};

const EMPTY_BLOCK: Block = { kind: "paragraph", text: "" };

/**
 * P1.12 的块编辑器以 Markdown 为持久化格式：
 * - 每个非空行是一个块；
 * - 支持标题、引用、列表、代码块；
 * - 识别图片与附件标记，避免编辑旧条目时把它们当成普通段落文本。
 */
export function parseBlocks(markdown: string): Block[] {
  const lines = markdown.replace(/\r\n/g, "\n").split("\n");
  const blocks: Block[] = [];
  let codeBuffer: string[] | null = null;

  for (const line of lines) {
    const trimmed = line.trim();

    if (codeBuffer) {
      if (trimmed === "```") {
        blocks.push({ kind: "code", text: codeBuffer.join("\n") });
        codeBuffer = null;
      } else {
        codeBuffer.push(line);
      }
      continue;
    }

    if (trimmed === "```") {
      codeBuffer = [];
      continue;
    }
    if (trimmed === "") {
      continue;
    }
    if (line.startsWith("# ")) {
      blocks.push({ kind: "heading1", text: line.slice(2) });
      continue;
    }
    if (line.startsWith("## ")) {
      blocks.push({ kind: "heading2", text: line.slice(3) });
      continue;
    }
    if (line.startsWith("> ")) {
      blocks.push({ kind: "quote", text: line.slice(2) });
      continue;
    }
    if (line.startsWith("- ")) {
      blocks.push({ kind: "bullet", text: line.slice(2) });
      continue;
    }
    const image = trimmed.match(/^!\[([^\]]*)\]\(([^)\s]+)\)$/);
    if (image) {
      blocks.push({
        kind: "image",
        text: "",
        data: {
          type: "image",
          src: image[2],
          alt: image[1],
          caption: "",
        },
      });
      continue;
    }
    const attachment = trimmed.match(/^\[attachment:([^\]]*)\]\(([^)\s]+)\)$/);
    if (attachment) {
      blocks.push({
        kind: "attachment",
        text: "",
        data: {
          type: "attachment",
          name: attachment[1],
          path: attachment[2],
          mime: "",
        },
      });
      continue;
    }
    blocks.push({ kind: "paragraph", text: line });
  }

  if (codeBuffer) {
    blocks.push({ kind: "code", text: codeBuffer.join("\n") });
  }

  return blocks.length > 0 ? blocks : [{ ...EMPTY_BLOCK }];
}

export function serializeBlocks(blocks: Block[]): string {
  const lines: string[] = [];
  for (const block of blocks) {
    switch (block.kind) {
      case "heading1":
        lines.push(`# ${block.text}`);
        break;
      case "heading2":
        lines.push(`## ${block.text}`);
        break;
      case "quote":
        lines.push(`> ${block.text}`);
        break;
      case "bullet":
        lines.push(`- ${block.text}`);
        break;
      case "code":
        lines.push("```\n" + block.text + "\n```");
        break;
      case "image": {
        const data = block.data as { src?: string; alt?: string; caption?: string } | undefined;
        lines.push(`![${data?.alt ?? ""}](${data?.src ?? ""})`);
        if (data?.caption) lines.push(data.caption);
        break;
      }
      case "attachment": {
        const data = block.data as { name?: string; path?: string } | undefined;
        lines.push(`[attachment:${data?.name ?? ""}](${data?.path ?? ""})`);
        break;
      }
      case "paragraph":
      case "table":
      case "callout":
        lines.push(block.text);
        break;
    }
  }
  return lines.join("\n\n").trimEnd();
}

/**
 * 把 Markdown 编辑结果转成服务端结构化文档。
 * 同一位置、同类型、同文本的旧块会复用 id；其余块生成新 id。
 * P1.17 仍不重建 marks/嵌套，复杂块保存时会被扁平化。
 */
export function toBlockDocument(
  markdown: string,
  existing: StructuredBlock[] = [],
): BlockDocument {
  const flat = parseBlocks(markdown);
  return {
    schema_version: 1,
    blocks: flat.map((block, index) => {
      const previous = existing[index];
      const reusable =
        previous &&
        previous.kind === block.kind &&
        previous.text === block.text &&
        previous.children.length === 0;
      return {
        id: reusable ? previous.id : crypto.randomUUID(),
        kind: block.kind,
        text: block.text,
        marks: reusable ? previous.marks : [],
        data: block.data ?? { type: "none" },
        children: [],
      };
    }),
  };
}

export function normalizeMediaBlocks(blocks: StructuredBlock[]): StructuredBlock[] {
  return blocks.map((block) => {
    const image = block.kind === "paragraph"
      ? block.text.trim().match(/^!\[([^\]]*)\]\(([^)\s]+)\)$/)
      : null;
    if (image) {
      return {
        ...block,
        kind: "image",
        text: "",
        data: {
          type: "image",
          src: image[2],
          alt: image[1],
          caption: "",
        },
        children: [],
      };
    }
    const attachment = block.kind === "paragraph"
      ? block.text.trim().match(/^\[attachment:([^\]]*)\]\(([^)\s]+)\)$/)
      : null;
    if (attachment) {
      return {
        ...block,
        kind: "attachment",
        text: "",
        data: {
          type: "attachment",
          name: attachment[1],
          path: attachment[2],
          mime: "",
        },
        children: [],
      };
    }
    return {
      ...block,
      children: normalizeMediaBlocks(block.children),
    };
  });
}

export type RichBlock = StructuredBlock;

export function emptyBlock(kind: BlockKind = "paragraph"): RichBlock {
  const base: RichBlock = {
    id: crypto.randomUUID(),
    kind,
    text: "",
    marks: [],
    data: { type: "none" },
    children: [],
  };
  switch (kind) {
    case "table":
      base.data = { type: "table", headers: ["列 1", "列 2"], rows: [["", ""]] };
      break;
    case "image":
      base.data = { type: "image", src: "", alt: "", caption: "" };
      break;
    case "attachment":
      base.data = { type: "attachment", name: "", path: "", mime: "" };
      break;
    case "callout":
      base.data = { type: "callout", tone: "note" };
      break;
  }
  return base;
}

export function normalizeBlocks(blocks: RichBlock[]): RichBlock[] {
  return blocks.length > 0 ? blocks : [emptyBlock()];
}

export function blocksToMarkdown(blocks: RichBlock[], depth = 0): string {
  return renderRichLines(blocks, depth).join("\n").trimEnd();
}

function renderRichLines(blocks: RichBlock[], depth: number): string[] {
  const lines: string[] = [];
  const prefix = "  ".repeat(depth);
  for (const block of blocks) {
    switch (block.kind) {
      case "heading1":
        lines.push(`${prefix}# ${block.text}`);
        break;
      case "heading2":
        lines.push(`${prefix}## ${block.text}`);
        break;
      case "quote":
        lines.push(`${prefix}> ${block.text}`);
        break;
      case "bullet":
        lines.push(`${prefix}- ${block.text}`);
        if (block.children.length > 0) {
          lines.push(...renderRichLines(block.children, depth + 1));
        }
        break;
      case "code":
        lines.push(`${prefix}${"```"}`);
        lines.push(...block.text.split("\n").map((line) => `${prefix}${line}`));
        lines.push(`${prefix}${"```"}`);
        break;
      case "table": {
        const data = block.data as { headers?: string[]; rows?: string[][] };
        const headers = data.headers ?? [];
        const rows = data.rows ?? [];
        lines.push(`${prefix}| ${headers.join(" | ")} |`);
        lines.push(`${prefix}| ${headers.map(() => "---").join(" | ")} |`);
        for (const row of rows) {
          lines.push(`${prefix}| ${row.join(" | ")} |`);
        }
        break;
      }
      case "image": {
        const data = block.data as { src?: string; alt?: string; caption?: string };
        lines.push(`${prefix}![${data.alt ?? ""}](${data.src ?? ""})`);
        if (data.caption) lines.push(`${prefix}${data.caption}`);
        break;
      }
      case "attachment": {
        const data = block.data as { name?: string; path?: string };
        lines.push(`${prefix}[attachment:${data.name ?? ""}](${data.path ?? ""})`);
        break;
      }
      case "callout": {
        const data = block.data as { tone?: string };
        lines.push(`${prefix}> [!${data.tone ?? "note"}] ${block.text}`);
        break;
      }
      default:
        lines.push(`${prefix}${block.text}`);
    }
  }
  return lines;
}
