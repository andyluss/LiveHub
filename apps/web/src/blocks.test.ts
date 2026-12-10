import { describe, expect, it } from "vitest";
import { parseBlocks, serializeBlocks, toBlockDocument } from "./blocks";
import type { StructuredBlock } from "./api";

describe("blocks", () => {
  it("parses and serializes the supported Markdown blocks", () => {
    const markdown = [
      "# Title",
      "",
      "Paragraph",
      "",
      "> Quote",
      "",
      "- Bullet",
      "",
      "```",
      "const x = 1;",
      "```",
    ].join("\n");

    const blocks = parseBlocks(markdown);
    expect(blocks.map((block) => block.kind)).toEqual([
      "heading1",
      "paragraph",
      "quote",
      "bullet",
      "code",
    ]);
    expect(serializeBlocks(blocks)).toBe(markdown);
  });

  it("keeps a single empty paragraph for empty input", () => {
    const blocks = parseBlocks("");
    expect(blocks).toEqual([{ kind: "paragraph", text: "" }]);
  });

  it("reuses ids for unchanged blocks and creates new ids for changed blocks", () => {
    const existing: StructuredBlock[] = [
      {
        id: "stable-id",
        kind: "paragraph",
        text: "before",
        marks: [],
        data: { type: "none" },
        children: [],
      },
    ];

    const unchanged = toBlockDocument("before", existing);
    expect(unchanged.blocks[0]?.id).toBe("stable-id");

    const changed = toBlockDocument("after", existing);
    expect(changed.blocks[0]?.id).not.toBe("stable-id");
    expect(changed.blocks[0]?.text).toBe("after");
  });
});


describe("blocksToMarkdown", () => {
  it("keeps rich block data and nested bullets", async () => {
    const { blocksToMarkdown } = await import("./blocks");
    const markdown = blocksToMarkdown([
      {
        id: "p",
        kind: "paragraph",
        text: "intro",
        marks: [],
        data: { type: "none" },
        children: [],
      },
      {
        id: "t",
        kind: "table",
        text: "",
        marks: [],
        data: { type: "table", headers: ["A"], rows: [["1"]] },
        children: [],
      },
      {
        id: "b",
        kind: "bullet",
        text: "parent",
        marks: [],
        data: { type: "none" },
        children: [
          {
            id: "c",
            kind: "paragraph",
            text: "child",
            marks: [],
            data: { type: "none" },
            children: [],
          },
        ],
      },
    ]);
    expect(markdown).toContain("| A |");
    expect(markdown).toContain("- parent");
    expect(markdown).toContain("  child");
  });
});
