import { fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";
import BlockEditor from "./BlockEditor";
import { normalizeBlocks, type RichBlock } from "./blocks";

const paragraph: RichBlock = {
  id: "block-1",
  kind: "paragraph",
  text: "hello",
  marks: [],
  data: { type: "none" },
  children: [],
};

describe("BlockEditor", () => {
  it("switches a paragraph to a table and emits structured data", () => {
    const onChange = vi.fn();
    render(<BlockEditor blocks={[paragraph]} onChange={onChange} />);

    fireEvent.change(screen.getByLabelText("块类型 0"), {
      target: { value: "table" },
    });

    expect(onChange).toHaveBeenCalled();
    const [blocks] = onChange.mock.calls.at(-1) as [RichBlock[]];
    expect(blocks[0].kind).toBe("table");
    expect(blocks[0].data).toMatchObject({
      type: "table",
      headers: ["列 1", "列 2"],
    });
  });

  it("edits the implicit first block when blocks is empty", () => {
    function Harness() {
      const [blocks, setBlocks] = useState<RichBlock[]>([]);
      return <BlockEditor blocks={blocks} onChange={(next) => setBlocks(next)} />;
    }
    render(<Harness />);

    fireEvent.change(screen.getByRole("textbox"), {
      target: { value: "typed before adding a block" },
    });

    expect(screen.getByRole("textbox")).toHaveValue("typed before adding a block");
  });

  it("adds a row to a table and supports undo", () => {
    const table = normalizeBlocks([])[0];
    table.kind = "table";
    table.data = { type: "table", headers: ["A"], rows: [[""]] };
    function Harness() {
      const [blocks, setBlocks] = useState<RichBlock[]>([table]);
      return <BlockEditor blocks={blocks} onChange={(next) => setBlocks(next)} />;
    }
    render(<Harness />);

    fireEvent.click(screen.getByRole("button", { name: "+ 行" }));
    fireEvent.click(screen.getByRole("button", { name: "撤销" }));
    expect(screen.getByRole("button", { name: "撤销" })).toBeDisabled();
  });
});
