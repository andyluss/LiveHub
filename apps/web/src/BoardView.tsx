import type { Item, Lifecycle } from "./api";
import { itemMedia, thumbnailUrl } from "./media";

export type BoardGroupBy = "lifecycle" | "tag" | "collection";

const LIFECYCLE_COLUMNS: { id: Lifecycle; label: string }[] = [
  { id: "active", label: "活跃" },
  { id: "archived", label: "已归档" },
  { id: "trashed", label: "回收站" },
];

type Column = {
  id: string;
  label: string;
  lifecycle?: Lifecycle;
  items: Item[];
};

type Props = {
  items: Item[];
  busy: boolean;
  groupBy: BoardGroupBy;
  visibleColumns: Lifecycle[];
  visibleGroupColumns: string[];
  onEdit: (item: Item) => void;
  onHistory: (item: Item) => void;
  onMove: (item: Item, lifecycle: Lifecycle) => void;
};

function buildColumns(
  items: Item[],
  groupBy: BoardGroupBy,
  visibleColumns: Lifecycle[],
  visibleGroupColumns: string[],
): Column[] {
  if (groupBy === "lifecycle") {
    return LIFECYCLE_COLUMNS.filter((column) =>
      visibleColumns.includes(column.id),
    ).map((column) => ({
      ...column,
      lifecycle: column.id,
      items: items.filter((item) => item.lifecycle === column.id),
    }));
  }

  const labels = new Map<string, Item[]>();
  for (const item of items) {
    const values = groupBy === "tag" ? item.tags : item.collections;
    if (values.length === 0) {
      const uncategorized = labels.get("未分类") ?? [];
      uncategorized.push(item);
      labels.set("未分类", uncategorized);
      continue;
    }
    for (const value of values) {
      const bucket = labels.get(value) ?? [];
      bucket.push(item);
      labels.set(value, bucket);
    }
  }
  const columns = Array.from(labels.entries())
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([label, columnItems]) => ({ id: label, label, items: columnItems }));
  if (visibleGroupColumns.length === 0) return columns;
  const visible = columns.filter((column) => visibleGroupColumns.includes(column.id));
  return visible.length > 0 ? visible : columns;
}

export default function BoardView({
  items,
  busy,
  groupBy,
  visibleColumns,
  visibleGroupColumns,
  onEdit,
  onHistory,
  onMove,
}: Props) {
  const columns = buildColumns(items, groupBy, visibleColumns, visibleGroupColumns);
  return (
    <div className={`board board-${groupBy}`} aria-label="看板">
      {columns.map((column) => (
        <section
          className={`board-column${column.lifecycle ? " draggable-column" : ""}`}
          key={column.id}
          onDragOver={(event) => {
            if (column.lifecycle) event.preventDefault();
          }}
          onDrop={(event) => {
            if (!column.lifecycle) return;
            event.preventDefault();
            const id = event.dataTransfer.getData("text/livehub-item");
            const item = items.find((candidate) => candidate.id === id);
            if (item && item.lifecycle !== column.lifecycle) {
              onMove(item, column.lifecycle);
            }
          }}
        >
          <header>
            <h3>{column.label}</h3>
            <span className="mono">{column.items.length}</span>
          </header>
          <div className="board-stack">
            {column.items.length === 0 ? (
              <p className="hint">这一列是空的。</p>
            ) : (
              column.items.map((item) => (
                <article
                  className="board-card"
                  key={`${column.id}-${item.id}`}
                  draggable={Boolean(column.lifecycle)}
                  onDragStart={(event) => {
                    if (!column.lifecycle) return;
                    event.dataTransfer.setData("text/livehub-item", item.id);
                    event.dataTransfer.effectAllowed = "move";
                  }}
                >
                  <h4>{item.title}</h4>
                  {(() => {
                    const cover = itemMedia(item).images[0];
                    return cover ? (
                      <img
                        className="board-cover"
                        src={thumbnailUrl(cover.src)}
                        alt={cover.alt}
                        loading="lazy"
                        onError={(event) => {
                          const imageElement = event.currentTarget;
                          if (imageElement.dataset.fallback === "1") return;
                          imageElement.dataset.fallback = "1";
                          imageElement.src = cover.src;
                        }}
                      />
                    ) : null;
                  })()}
                  {item.body ? <p>{item.body.slice(0, 160)}</p> : null}
                  {item.tags.length > 0 || item.collections.length > 0 ? (
                    <div className="board-labels">
                      {item.tags.map((tag) => `#${tag}`).join(" ")}
                      {item.tags.length > 0 && item.collections.length > 0 ? " · " : ""}
                      {item.collections.join(" · ")}
                    </div>
                  ) : null}
                  <div className="board-meta">
                    <span className="mono">v{item.version}</span>
                    <span>{item.updated_at.slice(0, 10)}</span>
                  </div>
                  <div className="board-actions">
                    <button
                      type="button"
                      className="small"
                      onClick={() => onEdit(item)}
                      disabled={busy || item.lifecycle !== "active"}
                    >
                      编辑
                    </button>
                    <button
                      type="button"
                      className="small"
                      onClick={() => onHistory(item)}
                      disabled={busy}
                    >
                      历史
                    </button>
                  </div>
                </article>
              ))
            )}
          </div>
        </section>
      ))}
    </div>
  );
}
