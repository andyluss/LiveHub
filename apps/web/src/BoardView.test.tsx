import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import BoardView from "./BoardView";
import type { Item } from "./api";

function item(overrides: Partial<Item>): Item {
  return {
    id: "item-1",
    title: "Item",
    body: "Body",
    created_at: "2026-12-10T00:00:00Z",
    updated_at: "2026-12-10T00:00:00Z",
    version: 1,
    lifecycle: "active",
    tags: [],
    collections: [],
    relations: [],
    blocks: { schema_version: 1, blocks: [] },
    ...overrides,
  };
}

describe("BoardView", () => {
  it("groups items into lifecycle columns and shows counts", () => {
    render(
      <BoardView
        items={[
          item({ id: "a", title: "Active item" }),
          item({ id: "b", title: "Archived item", lifecycle: "archived" }),
          item({ id: "c", title: "Trashed item", lifecycle: "trashed" }),
        ]}
        busy={false}
        groupBy="lifecycle"
        visibleColumns={["active", "archived", "trashed"]}
        visibleGroupColumns={[]}
        onEdit={() => {}}
        onHistory={() => {}}
        onMove={() => {}}
      />,
    );

    expect(screen.getByRole("heading", { name: "活跃" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "已归档" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "回收站" })).toBeInTheDocument();
    expect(screen.getByText("Active item")).toBeInTheDocument();
    expect(screen.getByText("Archived item")).toBeInTheDocument();
  });

  it("can group the board by tag", () => {
    render(
      <BoardView
        items={[
          item({ id: "a", title: "Rust item", tags: ["rust"] }),
          item({ id: "b", title: "Go item", tags: ["go"] }),
          item({ id: "c", title: "Untagged item" }),
        ]}
        busy={false}
        groupBy="tag"
        visibleColumns={["active", "archived", "trashed"]}
        visibleGroupColumns={[]}
        onEdit={() => {}}
        onHistory={() => {}}
        onMove={() => {}}
      />,
    );

    expect(screen.getByRole("heading", { name: "rust" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "go" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "未分类" })).toBeInTheDocument();
  });

  it("filters tag columns by the selected group columns", () => {
    render(
      <BoardView
        items={[
          item({ id: "a", title: "Rust item", tags: ["rust"] }),
          item({ id: "b", title: "Go item", tags: ["go"] }),
        ]}
        busy={false}
        groupBy="tag"
        visibleColumns={["active", "archived", "trashed"]}
        visibleGroupColumns={["rust"]}
        onEdit={() => {}}
        onHistory={() => {}}
        onMove={() => {}}
      />,
    );

    expect(screen.getByRole("heading", { name: "rust" })).toBeInTheDocument();
    expect(screen.queryByRole("heading", { name: "go" })).not.toBeInTheDocument();
  });

  it("calls onMove when a card is dropped on another lifecycle column", () => {
    const onMove = vi.fn();
    render(
      <BoardView
        items={[item({ id: "a", title: "Active item" })]}
        busy={false}
        groupBy="lifecycle"
        visibleColumns={["active", "archived", "trashed"]}
        visibleGroupColumns={[]}
        onEdit={() => {}}
        onHistory={() => {}}
        onMove={onMove}
      />,
    );

    const card = screen.getByText("Active item").closest("article")!;
    const archived = screen.getByRole("heading", { name: "已归档" }).closest("section")!;
    const store = new Map<string, string>();
    const dataTransfer = {
      setData: (type: string, value: string) => store.set(type, value),
      getData: (type: string) => store.get(type) ?? "",
      effectAllowed: "move",
    };
    fireEvent.dragStart(card, { dataTransfer });
    fireEvent.drop(archived, { dataTransfer });
    expect(onMove).toHaveBeenCalledWith(expect.objectContaining({ id: "a" }), "archived");
  });

  it("calls edit/history and disables edit for non-active items", () => {
    const onEdit = vi.fn();
    const onHistory = vi.fn();
    render(
      <BoardView
        items={[
          item({ id: "a", title: "Active item" }),
          item({ id: "b", title: "Archived item", lifecycle: "archived" }),
        ]}
        busy={false}
        groupBy="lifecycle"
        visibleColumns={["active", "archived", "trashed"]}
        visibleGroupColumns={[]}
        onEdit={onEdit}
        onHistory={onHistory}
        onMove={() => {}}
      />,
    );

    const activeCard = screen.getByText("Active item").closest("article");
    const archivedCard = screen.getByText("Archived item").closest("article");
    expect(activeCard).not.toBeNull();
    expect(archivedCard).not.toBeNull();

    fireEvent.click(activeCard!.querySelector("button")!);
    expect(onEdit).toHaveBeenCalledTimes(1);
    expect(
      Array.from(archivedCard!.querySelectorAll("button")).find(
        (button) => button.textContent === "编辑",
      ),
    ).toBeDisabled();
    fireEvent.click(
      Array.from(activeCard!.querySelectorAll("button")).find(
        (button) => button.textContent === "历史",
      )!,
    );
    expect(onHistory).toHaveBeenCalledTimes(1);
  });
});
