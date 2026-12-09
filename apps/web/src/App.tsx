import {
  useEffect,
  useRef,
  useState,
  type ChangeEvent,
  type FormEvent,
} from "react";
import {
  createItem,
  formatDate,
  getStats,
  importSnapshot,
  listItems,
  recentEvents,
  searchItems,
  shortHash,
  type AuditEvent,
  type Item,
  type Stats,
} from "./api";

type Theme = "dark" | "light";

const EMPTY_STATS: Stats = { items: 0, events: 0 };

function initialTheme(): Theme {
  const stored = window.localStorage.getItem("livehub.theme");
  return stored === "light" ? "light" : "dark";
}

export default function App() {
  const [items, setItems] = useState<Item[]>([]);
  const [events, setEvents] = useState<AuditEvent[]>([]);
  const [stats, setStats] = useState<Stats>(EMPTY_STATS);
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  const [query, setQuery] = useState("");
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState("正在连接本地 daemon…");
  const [error, setError] = useState<string | null>(null);
  const [theme, setTheme] = useState<Theme>(initialTheme);
  const fileInput = useRef<HTMLInputElement>(null);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    window.localStorage.setItem("livehub.theme", theme);
  }, [theme]);

  useEffect(() => {
    void refresh();
  }, []);

  async function refresh(): Promise<void> {
    try {
      const [nextItems, nextEvents, nextStats] = await Promise.all([
        listItems(100),
        recentEvents(30),
        getStats(),
      ]);
      setItems(nextItems);
      setEvents(nextEvents);
      setStats(nextStats);
      setError(null);
      setStatus(`已连接 · ${nextStats.items} 条目 / ${nextStats.events} 事件`);
    } catch (err) {
      setError(asMessage(err));
      setStatus("连接失败");
    }
  }

  async function handleCreate(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!title.trim()) {
      setError("标题不能为空。");
      return;
    }

    setBusy(true);
    setError(null);
    try {
      await createItem(title, body);
      setTitle("");
      setBody("");
      setQuery("");
      await refresh();
      setStatus("已创建条目");
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function handleSearch(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setBusy(true);
    setError(null);
    try {
      const next = query.trim()
        ? await searchItems(query.trim(), 100)
        : await listItems(100);
      setItems(next);
      setStatus(query.trim() ? `搜索 “${query.trim()}” · ${next.length} 条` : "信息流");
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function handleImport(event: ChangeEvent<HTMLInputElement>) {
    const input = event.currentTarget;
    const file = input.files?.[0];
    if (!file) {
      return;
    }

    setBusy(true);
    setError(null);
    try {
      const report = await importSnapshot(file);
      await refresh();
      setStatus(`已导入 ${report.items} 条目 / ${report.events} 事件`);
    } catch (err) {
      setError(asMessage(err));
    } finally {
      input.value = "";
      setBusy(false);
    }
  }

  function handleExport() {
    window.location.assign("/api/export");
  }

  return (
    <div className="app-shell">
      <header className="topbar">
        <div className="brand">
          <div className="brand-mark">LH</div>
          <div>
            <strong>LiveHub</strong>
            <span>local-first information hub · P0</span>
          </div>
        </div>
        <div className="topbar-meta">
          <span className="pill">{stats.items} 条目</span>
          <span className="pill">{stats.events} 事件</span>
          <button
            type="button"
            className="ghost"
            onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
            aria-label="切换主题"
          >
            {theme === "dark" ? "浅色" : "深色"}
          </button>
        </div>
      </header>

      {error ? (
        <div className="banner error" role="alert">
          {error}
        </div>
      ) : null}

      <div className="workspace">
        <aside className="panel capture">
          <h2>快速捕获</h2>
          <form onSubmit={handleCreate} className="stack">
            <label htmlFor="title">标题</label>
            <input
              id="title"
              value={title}
              onChange={(event) => setTitle(event.target.value)}
              placeholder="今天要记住什么？"
              maxLength={2000}
              autoFocus
            />
            <label htmlFor="body">内容</label>
            <textarea
              id="body"
              value={body}
              onChange={(event) => setBody(event.target.value)}
              placeholder="纯文本。P1 会换成块编辑器。"
              rows={8}
            />
            <button type="submit" className="primary" disabled={busy}>
              {busy ? "保存中…" : "保存条目"}
            </button>
          </form>

          <div className="divider" />

          <h3>数据主权</h3>
          <div className="stack">
            <button type="button" onClick={handleExport} disabled={busy}>
              导出快照
            </button>
            <button
              type="button"
              onClick={() => fileInput.current?.click()}
              disabled={busy}
            >
              导入快照
            </button>
            <input
              ref={fileInput}
              type="file"
              accept="application/json,.json"
              hidden
              onChange={handleImport}
            />
            <p className="hint">
              P0 的恢复只接受空 vault；导入会保留事件日志与哈希链。
            </p>
          </div>
        </aside>

        <main className="panel main">
          <div className="main-head">
            <div>
              <h2>信息流</h2>
              <p className="status">{status}</p>
            </div>
            <form className="search" onSubmit={handleSearch}>
              <label htmlFor="search" className="sr-only">
                搜索
              </label>
              <input
                id="search"
                value={query}
                onChange={(event) => setQuery(event.target.value)}
                placeholder="搜索标题或正文…"
              />
              <button type="submit" disabled={busy}>
                搜索
              </button>
            </form>
          </div>

          <div className="list" aria-live="polite">
            {items.length === 0 ? (
              <div className="empty">
                <strong>还没有条目</strong>
                <span>从左侧写下第一条，或导入一个快照。</span>
              </div>
            ) : (
              items.map((item) => (
                <article className="item" key={item.id}>
                  <div className="item-head">
                    <h3>{item.title}</h3>
                    <span className="mono">v{item.version}</span>
                  </div>
                  {item.body ? <p className="item-body">{item.body}</p> : null}
                  <div className="item-meta">
                    <span>{formatDate(item.created_at)}</span>
                    <span className="mono">{item.id.slice(0, 12)}…</span>
                  </div>
                </article>
              ))
            )}
          </div>
        </main>

        <aside className="panel activity">
          <div className="activity-head">
            <h2>活动 / 审计</h2>
            <span className="mono">{events.length}</span>
          </div>
          {events.length === 0 ? (
            <p className="hint">创建条目后，这里会出现不可变事件记录。</p>
          ) : (
            <ol className="events">
              {events.map((event) => (
                <li key={event.event_id}>
                  <div className="event-type">{event.event_type}</div>
                  <div className="event-meta">
                    <time>{formatDate(event.recorded_at)}</time>
                    <span className="mono">{shortHash(event.hash)}</span>
                  </div>
                </li>
              ))}
            </ol>
          )}
        </aside>
      </div>

      <footer className="footer">
        <span>LiveHub P0 skeleton</span>
        <span>SQLite journal + projection · JSON-RPC · React</span>
      </footer>
    </div>
  );
}

function asMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}
