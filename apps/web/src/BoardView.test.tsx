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
        onEdit={() => {}}
        onHistory={() => {}}
      />,
    );

    expect(screen.getByRole("heading", { name: "活跃" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "已归档" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "回收站" })).toBeInTheDocument();
    expect(screen.getByText("Active item")).toBeInTheDocument();
    expect(screen.getByText("Archived item")).toBeInTheDocument();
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
        onEdit={onEdit}
        onHistory={onHistory}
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
