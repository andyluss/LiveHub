import type { Item, Lifecycle } from "./api";

const COLUMNS: { id: Lifecycle; label: string }[] = [
  { id: "active", label: "活跃" },
  { id: "archived", label: "已归档" },
  { id: "trashed", label: "回收站" },
];

type Props = {
  items: Item[];
  busy: boolean;
  onEdit: (item: Item) => void;
  onHistory: (item: Item) => void;
};

export default function BoardView({ items, busy, onEdit, onHistory }: Props) {
  return (
    <div className="board" aria-label="状态看板">
      {COLUMNS.map((column) => {
        const columnItems = items.filter((item) => item.lifecycle === column.id);
        return (
          <section className="board-column" key={column.id}>
            <header>
              <h3>{column.label}</h3>
              <span className="mono">{columnItems.length}</span>
            </header>
            <div className="board-stack">
              {columnItems.length === 0 ? (
                <p className="hint">这一列是空的。</p>
              ) : (
                columnItems.map((item) => (
                  <article className="board-card" key={item.id}>
                    <h4>{item.title}</h4>
                    {item.body ? <p>{item.body.slice(0, 160)}</p> : null}
                    {item.tags.length > 0 || item.collections.length > 0 ? (
                      <div className="board-labels">
                        {item.tags.map((tag) => `#${tag}`).join(" ") }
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
        );
      })}
    </div>
  );
}
