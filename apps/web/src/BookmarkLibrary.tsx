import { useEffect, useState } from "react";
import { Banner } from "@livehub/ui";
import {
  formatDate,
  getBookmarkFacets,
  listStagedBookmarks,
  promoteBookmarks,
  runPluginAction,
  updateStagedBookmarks,
  type BookmarkFacets,
  type BookmarkList,
  type StagedBookmark,
} from "./api";

const PAGE_SIZE = 50;

function splitLabels(value: string): string[] {
  return [...new Set(value.split(/[,，]/).map((part) => part.trim()).filter(Boolean))];
}

function safeHttpUrl(value: string): boolean {
  return value.startsWith("http://") || value.startsWith("https://");
}

export default function BookmarkLibrary({ onPromoted }: { onPromoted: () => void }) {
  const [facets, setFacets] = useState<BookmarkFacets>({
    profiles: [],
    folders: [],
    domains: [],
    statuses: [],
    duplicate_groups: 0,
  });
  const [list, setList] = useState<BookmarkList>({ bookmarks: [], total: 0 });
  const [loading, setLoading] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [profile, setProfile] = useState("");
  const [folder, setFolder] = useState("");
  const [domain, setDomain] = useState("");
  const [status, setStatus] = useState("");
  const [duplicateOnly, setDuplicateOnly] = useState(false);
  const [query, setQuery] = useState("");
  const [search, setSearch] = useState("");
  const [offset, setOffset] = useState(0);
  const [tagsText, setTagsText] = useState("");
  const [collectionsText, setCollectionsText] = useState("");

  async function loadFacets() {
    try {
      setFacets(await getBookmarkFacets());
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }

  async function loadList() {
    setLoading(true);
    setError(null);
    try {
      let folderPath: string[] | undefined;
      if (folder) {
        try {
          const parsed = JSON.parse(folder);
          if (Array.isArray(parsed)) folderPath = parsed;
        } catch {
          folderPath = undefined;
        }
      }
      const result = await listStagedBookmarks({
        source_id: profile || undefined,
        folder_path: folderPath,
        domain: domain || undefined,
        status: status || undefined,
        duplicate_only: duplicateOnly,
        query: search.trim() || undefined,
        limit: PAGE_SIZE,
        offset,
      });
      setList(result);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void loadFacets();
  }, []);

  useEffect(() => {
    void loadList();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [profile, folder, domain, status, duplicateOnly, search, offset]);

  const allSelected =
    list.bookmarks.length > 0 && list.bookmarks.every((entry) => selected.has(entry.id));
  const profileLabels = new Map(facets.profiles.map((facet) => [facet.value, facet.label]));

  function toggle(id: string, checked: boolean) {
    setSelected((previous) => {
      const next = new Set(previous);
      if (checked) next.add(id);
      else next.delete(id);
      return next;
    });
  }

  function refresh() {
    void loadFacets();
    void loadList();
  }

  async function importStaged() {
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      const result = await runPluginAction<{
        total: number;
        inserted: number;
        updated: number;
      }>("chrome-bookmarks", "import");
      setMessage(
        `已更新暂存库：${result.result.total} 条（新增 ${result.result.inserted}，更新 ${result.result.updated}）`,
      );
      refresh();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function updateSelected(patch: {
    status?: string;
    tags?: string[];
    collections?: string[];
  }) {
    if (selected.size === 0) return;
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      const result = await updateStagedBookmarks([...selected], patch);
      setMessage(`已更新 ${result.updated} 条书签`);
      setSelected(new Set());
      refresh();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function promoteSelected() {
    if (selected.size === 0) return;
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      const result = await promoteBookmarks([...selected]);
      setMessage(
        `已提升 ${result.promoted.length} 条` +
          (result.skipped.length > 0 ? `，跳过 ${result.skipped.length} 条` : ""),
      );
      setSelected(new Set());
      refresh();
      onPromoted();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function saveClassification() {
    const tags = splitLabels(tagsText);
    const collections = splitLabels(collectionsText);
    if (tags.length === 0 && collections.length === 0) {
      setError("请填写目标标签或目标集合。");
      return;
    }
    await updateSelected({
      ...(tags.length > 0 ? { tags } : {}),
      ...(collections.length > 0 ? { collections } : {}),
    });
    setTagsText("");
    setCollectionsText("");
  }

  return (
    <div className="bookmark-library">
      <div className="bookmark-library-head">
        <div>
          <h4>书签暂存库</h4>
          <p className="hint">
            共 {list.total} 条 · 重复 URL 组 {facets.duplicate_groups} · 提升前可先分类或忽略
          </p>
        </div>
        <div className="bookmark-library-actions">
          <button type="button" className="small" onClick={refresh} disabled={loading || busy}>
            刷新
          </button>
          <button type="button" className="small" onClick={() => void importStaged()} disabled={busy}>
            {busy ? "处理中…" : "扫描并更新暂存库"}
          </button>
        </div>
      </div>

      <div className="bookmark-filters">
        <label>
          <span>Profile</span>
          <select
            value={profile}
            onChange={(event) => {
              setProfile(event.target.value);
              setOffset(0);
            }}
          >
            <option value="">全部 profile</option>
            {facets.profiles.map((facet) => (
              <option key={facet.value} value={facet.value}>
                {facet.label} ({facet.count})
              </option>
            ))}
          </select>
        </label>
        <label>
          <span>文件夹</span>
          <select
            value={folder}
            onChange={(event) => {
              setFolder(event.target.value);
              setOffset(0);
            }}
          >
            <option value="">全部文件夹</option>
            {facets.folders.map((facet) => (
              <option key={facet.value} value={facet.value}>
                {facet.label} ({facet.count})
              </option>
            ))}
          </select>
        </label>
        <label>
          <span>域名</span>
          <select
            value={domain}
            onChange={(event) => {
              setDomain(event.target.value);
              setOffset(0);
            }}
          >
            <option value="">全部域名</option>
            {facets.domains.map((facet) => (
              <option key={facet.value} value={facet.value}>
                {facet.value} ({facet.count})
              </option>
            ))}
          </select>
        </label>
        <label>
          <span>状态</span>
          <select
            value={status}
            onChange={(event) => {
              setStatus(event.target.value);
              setOffset(0);
            }}
          >
            <option value="">全部状态</option>
            <option value="new">new</option>
            <option value="kept">kept</option>
            <option value="ignored">ignored</option>
            <option value="promoted">promoted</option>
          </select>
        </label>
        <label className="bookmark-check">
          <input
            type="checkbox"
            checked={duplicateOnly}
            onChange={(event) => {
              setDuplicateOnly(event.target.checked);
              setOffset(0);
            }}
          />
          <span>只看重复 URL</span>
        </label>
        <form
          className="bookmark-search"
          onSubmit={(event) => {
            event.preventDefault();
            setSearch(query);
            setOffset(0);
          }}
        >
          <input
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder="标题或 URL"
            aria-label="搜索暂存书签"
          />
          <button type="submit" className="small">
            搜索
          </button>
        </form>
      </div>

      {message ? (
        <Banner tone="success" role="status">
          {message}
        </Banner>
      ) : null}
      {error ? (
        <Banner tone="error" role="alert">
          {error}
        </Banner>
      ) : null}

      {selected.size > 0 ? (
        <div className="bookmark-bulk">
          <strong>已选 {selected.size} 条</strong>
          <div className="bookmark-bulk-actions">
            <button type="button" className="small" onClick={() => void promoteSelected()} disabled={busy}>
              提升为条目
            </button>
            <button
              type="button"
              className="small"
              onClick={() => void updateSelected({ status: "new" })}
              disabled={busy}
            >
              恢复待处理
            </button>
            <button
              type="button"
              className="small danger"
              onClick={() => void updateSelected({ status: "ignored" })}
              disabled={busy}
            >
              忽略
            </button>
          </div>
          <div className="bookmark-classify">
            <input
              value={tagsText}
              onChange={(event) => setTagsText(event.target.value)}
              placeholder="目标标签（逗号分隔）"
              aria-label="目标标签"
            />
            <input
              value={collectionsText}
              onChange={(event) => setCollectionsText(event.target.value)}
              placeholder="目标集合（逗号分隔）"
              aria-label="目标集合"
            />
            <button
              type="button"
              className="small"
              onClick={() => void saveClassification()}
              disabled={busy || (!tagsText.trim() && !collectionsText.trim())}
            >
              保存分类
            </button>
          </div>
        </div>
      ) : null}

      <div className="bookmark-list">
        {list.bookmarks.length === 0 ? (
          <p className="hint">
            {loading ? "加载中…" : "暂无暂存书签。可先点击“扫描并更新暂存库”。"}
          </p>
        ) : (
          <>
            <div className="bookmark-list-head">
              <label className="bookmark-check">
                <input
                  type="checkbox"
                  checked={allSelected}
                  onChange={(event) => {
                    setSelected((previous) => {
                      const next = new Set(previous);
                      for (const entry of list.bookmarks) {
                        if (event.target.checked) next.add(entry.id);
                        else next.delete(entry.id);
                      }
                      return next;
                    });
                  }}
                />
                <span>本页全选</span>
              </label>
              <span className="hint">
                {offset + 1}–{Math.min(offset + PAGE_SIZE, list.total)} / {list.total}
              </span>
            </div>
            {list.bookmarks.map((entry) => (
              <BookmarkRow
                key={entry.id}
                entry={entry}
                profileLabel={profileLabels.get(entry.source_id) ?? entry.source_id}
                checked={selected.has(entry.id)}
                onToggle={(checked) => toggle(entry.id, checked)}
              />
            ))}
            <div className="bookmark-pagination">
              <button
                type="button"
                className="small"
                disabled={offset === 0 || loading}
                onClick={() => setOffset(Math.max(0, offset - PAGE_SIZE))}
              >
                上一页
              </button>
              <span className="hint">
                第 {Math.floor(offset / PAGE_SIZE) + 1} 页
              </span>
              <button
                type="button"
                className="small"
                disabled={offset + PAGE_SIZE >= list.total || loading}
                onClick={() => setOffset(offset + PAGE_SIZE)}
              >
                下一页
              </button>
            </div>
          </>
        )}
      </div>
    </div>
  );
}

function BookmarkRow({
  entry,
  profileLabel,
  checked,
  onToggle,
}: {
  entry: StagedBookmark;
  profileLabel: string;
  checked: boolean;
  onToggle: (checked: boolean) => void;
}) {
  const title = entry.title.trim() || entry.domain || entry.url_raw;
  const folder = entry.folder_path.length > 0 ? entry.folder_path.join(" / ") : "根目录";
  return (
    <div className={`bookmark-row ${checked ? "selected" : ""}`}>
      <input
        type="checkbox"
        checked={checked}
        onChange={(event) => onToggle(event.target.checked)}
        aria-label={`选择 ${title}`}
      />
      <div className="bookmark-main">
        <strong>{title}</strong>
        {safeHttpUrl(entry.url_raw) ? (
          <a href={entry.url_raw} target="_blank" rel="noreferrer">
            {entry.url_raw}
          </a>
        ) : (
          <span className="bookmark-unsafe-url">{entry.url_raw}</span>
        )}
        <div className="bookmark-meta">
          <span>{profileLabel}</span>
          <span>{folder}</span>
          {entry.domain ? <span>{entry.domain}</span> : null}
          {entry.date_added ? <span>{formatDate(entry.date_added)}</span> : null}
        </div>
        {entry.target_tags.length > 0 || entry.target_collections.length > 0 ? (
          <div className="bookmark-meta">
            {entry.target_tags.map((tag) => (
              <span key={`tag-${tag}`}>#{tag}</span>
            ))}
            {entry.target_collections.map((collection) => (
              <span key={`collection-${collection}`}>{collection}</span>
            ))}
          </div>
        ) : null}
      </div>
      <span className={`bookmark-status ${entry.status}`}>{entry.status}</span>
    </div>
  );
}
