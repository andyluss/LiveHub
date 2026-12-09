import type { BlockDocument, StructuredBlock } from "./api";

export type BlockKind =
  | "paragraph"
  | "heading1"
  | "heading2"
  | "quote"
  | "bullet"
  | "code";

export type Block = {
  kind: BlockKind;
  text: string;
};

const EMPTY_BLOCK: Block = { kind: "paragraph", text: "" };

/**
 * P1.12 的块编辑器以 Markdown 为持久化格式：
 * - 每个非空行是一个块；
 * - 支持标题、引用、列表、代码块；
 * - 暂不支持嵌套列表、表格、图片等富块。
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
      case "paragraph":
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
        data: { type: "none" },
        children: [],
      };
    }),
  };
}
