import {
  lazy,
  Suspense,
  useEffect,
  useRef,
  useState,
  type ChangeEvent,
  type FormEvent,
  type ReactNode,
} from "react";
import BlockEditor from "./BlockEditor";
import CollectionPicker from "./CollectionPicker";
import ChromeBookmarkReport from "./ChromeBookmarkReport";
import BookmarkLibrary from "./BookmarkLibrary";
import ItemMedia from "./ItemMedia";
import BoardView, { type BoardGroupBy } from "./BoardView";
import {
  Badge,
  Banner,
  Brand,
  ConfirmDialog,
  EmptyState,
  PromptDialog,
  Modal,
  UiCheckbox,
  UiSelect,
  SearchBar,
  TamaguiProvider,
  ToastHost,
  UiButton,
  toast,
  type SearchBarHandle,
} from "@livehub/ui";
import { config } from "@livehub/ui/config";

import {
  blocksToMarkdown,
  emptyBlock,
  normalizeBlocks,
  normalizeMediaBlocks,
  toBlockDocument,
} from "./blocks";
import {
  itemMedia,
  itemPreviewText,
  thumbnailUrl,
  type MediaImage,
} from "./media";
import type { PaletteCommand } from "./CommandPalette";
import { lineDiff } from "./diff";
const CommandPalette = lazy(() => import("./CommandPalette"));

import {
  archiveItem,
  bulkImportItems,
  createBackup,
  createCheckpoint,
  createCollection,
  createItem,
  createView,
  deleteCollection,
  deleteView,
  ensureSession,
  formatDate,
  gcAssets,
  getDiagnostics,
  getFacets,
  getStats,
  cancelRebuildSearch,
  getRebuildStatus,
  startRebuildSearch,
  applySyncPack,
  exportEncryptedBundle,
  exportSyncPack,
  fetchRss,
  listSyncPeers,
  pushSyncPeer,
  saveSyncPeer,
  deleteSyncPeer,
  getSyncStatus,
  importAssetBundle,
  importSnapshot,
  inspectBackup,
  pullSync,
  rotateSessionKey,
  itemHistory,
  listBacklinks,
  listBackups,
  listCollections,
  listItems,
  listPlugins,
  listViews,
  restoreBackup,
  restoreItemVersion,
  undoItem,
  uploadAsset,
  runPluginAction as runPluginActionRequest,
  renameCollection,
  recentEvents,
  restoreItem,
  searchPage,
  shortHash,
  trashItem,
  updateItem,
  verifyAudit,
  type ChromeBookmarkScanReport,
  type PluginCatalog,
  type PluginManifest,
  type PluginView,
  type AuditEvent,
  type AuditVerification,
  type Backup,
  type Backlink,
  type Collection,
  type Diagnostics,
  type Facets,
  type Item,
  type SyncPack,
  type SyncPeer,
  type SyncStatus,
  type RestoreManifest,
  type ItemRelation,
  type Lifecycle,
  type ItemVersion,
  type SavedView,
  type StructuredBlock,
  type SearchHighlight,
  type SearchPageItem,
  type Stats,
} from "./api";

type Theme = "dark" | "light";
type ThemeMode = Theme | "auto";
type Palette =
  | "livehub"
  | "nord"
  | "catppuccin"
  | "tokyo"
  | "solarized"
  | "rosepine"
  | "steampunk"
  | "dieselpunk"
  | "atompunk"
  | "cyberpunk"
  | "cassette-futurism"
  | "space-futurism"
  | "synthwave"
  | "vaporwave"
  | "y2k"
  | "frutiger-aero";
type Liveliness = "calm" | "lively";

const PALETTE_OPTIONS: { value: Palette; label: string }[] = [
  { value: "livehub", label: "LiveHub" },
  { value: "nord", label: "Nord" },
  { value: "catppuccin", label: "Catppuccin" },
  { value: "tokyo", label: "Tokyo Night" },
  { value: "solarized", label: "Solarized" },
  { value: "rosepine", label: "Rosé Pine" },
  { value: "steampunk", label: "蒸汽朋克" },
  { value: "dieselpunk", label: "柴油朋克" },
  { value: "atompunk", label: "原子朋克" },
  { value: "cyberpunk", label: "赛博朋克" },
  { value: "cassette-futurism", label: "磁带未来主义" },
  { value: "space-futurism", label: "太空未来主义" },
  { value: "synthwave", label: "合成器浪潮" },
  { value: "vaporwave", label: "蒸汽波" },
  { value: "y2k", label: "Y2K 美学" },
  { value: "frutiger-aero", label: "Frutiger Aero 美学" },
];
type View = Lifecycle | "all";

const PAGE_SIZE = 20;
const RECENT_EVENT_LIMIT = 30;
const EMPTY_STATS: Stats = { items: 0, events: 0 };
const VIEWS: { id: View; label: string }[] = [
  { id: "active", label: "活跃" },
  { id: "archived", label: "已归档" },
  { id: "trashed", label: "回收站" },
  { id: "all", label: "全部" },
];
const LIFECYCLE_LABELS: Record<Lifecycle, string> = {
  active: "活跃",
  archived: "已归档",
  trashed: "回收站",
};

type Shortcuts = {
  palette: string;
  newItem: string;
  search: string;
  theme: string;
};

const DEFAULT_SHORTCUTS: Shortcuts = {
  palette: "mod+k",
  newItem: "mod+shift+n",
  search: "mod+f",
  theme: "mod+shift+t",
};

function loadShortcuts(): Shortcuts {
  try {
    const saved = JSON.parse(
      window.localStorage.getItem("livehub.shortcuts") ?? "{}",
    ) as Partial<Shortcuts>;
    return { ...DEFAULT_SHORTCUTS, ...saved };
  } catch {
    return DEFAULT_SHORTCUTS;
  }
}

function matchesShortcut(event: KeyboardEvent, spec: string): boolean {
  const parts = spec.toLowerCase().split("+").map((part) => part.trim());
  const key = parts.at(-1) ?? "";
  const mod = event.metaKey || event.ctrlKey;
  if (parts.includes("mod") !== mod) return false;
  if (parts.includes("shift") !== event.shiftKey) return false;
  if (parts.includes("alt") !== event.altKey) return false;
  return event.key.toLowerCase() === key;
}

function initialThemeMode(): ThemeMode {
  const stored = window.localStorage.getItem("livehub.theme");
  return stored === "light" || stored === "dark" ? stored : "auto";
}

function systemColorScheme(): Theme {
  return window.matchMedia?.("(prefers-color-scheme: light)").matches ? "light" : "dark";
}

function initialPalette(): Palette {
  const stored = window.localStorage.getItem("livehub.palette");
  return PALETTE_OPTIONS.some((option) => option.value === stored)
    ? (stored as Palette)
    : "livehub";
}

type ConfirmRequest = {
  title: string;
  message: string;
  confirmLabel: string;
  cancelLabel?: string;
  action: () => void | Promise<void>;
};

type PromptRequest = {
  title: string;
  message?: string;
  label?: string;
  defaultValue?: string;
  placeholder?: string;
  inputType?: "text" | "url" | "password";
  confirmLabel?: string;
  action: (value: string) => void | Promise<void>;
};

export default function App() {
  const [items, setItems] = useState<Item[]>([]);
  const [events, setEvents] = useState<AuditEvent[]>([]);
  const [stats, setStats] = useState<Stats>(EMPTY_STATS);
  const [auditReport, setAuditReport] = useState<AuditVerification | null>(null);
  const [auditBusy, setAuditBusy] = useState(false);
  const [checkpointBusy, setCheckpointBusy] = useState(false);
  const [collectionsList, setCollectionsList] = useState<Collection[]>([]);
  const [newCollection, setNewCollection] = useState("");
  const [collectionError, setCollectionError] = useState<string | null>(null);
  const [backlinksByItem, setBacklinksByItem] = useState<Record<string, Backlink[]>>({});
  const [backlinkBusy, setBacklinkBusy] = useState<string | null>(null);
  const [uploading, setUploading] = useState(false);
  const [backups, setBackups] = useState<Backup[]>([]);
  const [diagnostics, setDiagnostics] = useState<Diagnostics | null>(null);
  const [backupBusy, setBackupBusy] = useState(false);
  const [gcBusy, setGcBusy] = useState(false);
  const [rebuildBusy, setRebuildBusy] = useState(false);
  const [bundleImporting, setBundleImporting] = useState(false);
  const [manifest, setManifest] = useState<RestoreManifest | null>(null);
  const [manifestBusy, setManifestBusy] = useState(false);
  const [syncStatus, setSyncStatus] = useState<SyncStatus | null>(null);
  const [syncReport, setSyncReport] = useState<import("./api").SyncApplyReport | null>(null);
  const [maintenanceOpen, setMaintenanceOpen] = useState(false);
  const [activityOpen, setActivityOpen] = useState(false);
  const [syncPeers, setSyncPeers] = useState<SyncPeer[]>([]);
  const [lastSyncPack, setLastSyncPack] = useState<SyncPack | null>(null);
  const [fieldChoices, setFieldChoices] = useState<
    Record<string, Record<string, "ours" | "theirs">>
  >({});
  const [syncBusy, setSyncBusy] = useState(false);
  const [peerUrl, setPeerUrl] = useState(
    () => window.localStorage.getItem("livehub.sync.peer") ?? "",
  );
  const [peerToken, setPeerToken] = useState(
    () => window.localStorage.getItem("livehub.sync.token") ?? "",
  );
  const [autoSync, setAutoSync] = useState(
    () => window.localStorage.getItem("livehub.sync.auto") === "1",
  );
  const [autoPush, setAutoPush] = useState(
    () => window.localStorage.getItem("livehub.sync.push") === "1",
  );
  const [selectedPeerId, setSelectedPeerId] = useState("");
  const [importingMarkdown, setImportingMarkdown] = useState(false);
  const [views, setViews] = useState<SavedView[]>([]);
  const [activeViewId, setActiveViewId] = useState<string | null>(null);
  const [sort, setSort] = useState("updated");
  const [filterTag, setFilterTag] = useState("");
  const [filterCollection, setFilterCollection] = useState("");
  const [facets, setFacets] = useState<Facets | null>(null);
  const [collectionTotals, setCollectionTotals] = useState<Record<string, number>>({});
  const [visibleColumns, setVisibleColumns] = useState<("active" | "archived" | "trashed")[]>(
    () => {
      const saved = window.localStorage.getItem("livehub.board.columns");
      if (!saved) return ["active", "archived", "trashed"];
      try {
        const parsed = JSON.parse(saved);
        return Array.isArray(parsed) && parsed.length > 0
          ? parsed.filter((value) =>
              ["active", "archived", "trashed"].includes(value),
            )
          : ["active", "archived", "trashed"];
      } catch {
        return ["active", "archived", "trashed"];
      }
    },
  );
  const [visibleGroupColumns, setVisibleGroupColumns] = useState<string[]>([]);
  const [groupBy, setGroupBy] = useState<BoardGroupBy>(() =>
    window.localStorage.getItem("livehub.board.group") === "tag"
      ? "tag"
      : window.localStorage.getItem("livehub.board.group") === "collection"
        ? "collection"
        : "lifecycle",
  );
  const [layout, setLayout] = useState<"list" | "table" | "board">(() => {
    const saved = window.localStorage.getItem("livehub.layout");
    return saved === "table" || saved === "board" ? saved : "list";
  });
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [paletteQuery, setPaletteQuery] = useState("");
  const [historyItem, setHistoryItem] = useState<Item | null>(null);
  const [detailedCaptureOpen, setDetailedCaptureOpen] = useState(false);
  const [pluginCatalog, setPluginCatalog] = useState<PluginCatalog>({
    plugins: [],
    errors: [],
  });
  const [pluginDialog, setPluginDialog] = useState<{
    plugin: PluginManifest;
    view: PluginView;
  } | null>(null);
  const [pluginReport, setPluginReport] = useState<ChromeBookmarkScanReport | null>(null);
  const [pluginBusy, setPluginBusy] = useState(false);
  const [pluginError, setPluginError] = useState<string | null>(null);
  const [pluginTab, setPluginTab] = useState<"report" | "library">("report");
  const [previewImage, setPreviewImage] = useState<MediaImage | null>(null);
  const [historyVersions, setHistoryVersions] = useState<ItemVersion[]>([]);
  const [historyBusy, setHistoryBusy] = useState(false);
  const [searchResults, setSearchResults] = useState<SearchPageItem[]>([]);
  const [searchTotal, setSearchTotal] = useState(0);
  const [searchHasMore, setSearchHasMore] = useState(false);
  const [searchCursor, setSearchCursor] = useState<string | null>(null);
  const [activeQuery, setActiveQuery] = useState("");
  const [title, setTitle] = useState("");
  const [, setBody] = useState("");
  const [tagsText, setTagsText] = useState("");
  const [collectionsText, setCollectionsText] = useState("");
  const [editingRelations, setEditingRelations] = useState<ItemRelation[]>([]);
  const [editingBlocks, setEditingBlocks] = useState<StructuredBlock[]>(() => [emptyBlock()]);
  const [relationTarget, setRelationTarget] = useState("");
  const [relationPredicate, setRelationPredicate] = useState("related_to");
  const [query, setQuery] = useState("");
  const [view, setView] = useState<View>("active");
  const [editing, setEditing] = useState<Item | null>(null);
  const [busy, setBusy] = useState(false);
  const [confirmRequest, setConfirmRequest] = useState<ConfirmRequest | null>(null);
  const [confirmBusy, setConfirmBusy] = useState(false);
  const [promptRequest, setPromptRequest] = useState<PromptRequest | null>(null);
  const [promptBusy, setPromptBusy] = useState(false);
  const [status, setStatus] = useState("正在连接本地 daemon…");
  const [error, setError] = useState<string | null>(null);
  const [themeMode, setThemeMode] = useState<ThemeMode>(initialThemeMode);
  const [palette, setPalette] = useState<Palette>(initialPalette);
  const [systemTheme, setSystemTheme] = useState<Theme>(() => systemColorScheme());
  const theme: Theme = themeMode === "auto" ? systemTheme : themeMode;
  const [density, setDensity] = useState<"comfortable" | "compact">(
    window.localStorage.getItem("livehub.density") === "compact"
      ? "compact"
      : "comfortable",
  );
  const [liveliness, setLiveliness] = useState<Liveliness>(() =>
    window.localStorage.getItem("livehub.liveliness") === "lively" ? "lively" : "calm",
  );
  const [experienceOpen, setExperienceOpen] = useState(false);
  const [shortcuts, setShortcuts] = useState<Shortcuts>(loadShortcuts);
  const [dragActive, setDragActive] = useState(false);
  const [autoRefresh, setAutoRefresh] = useState(
    () => window.localStorage.getItem("livehub.auto_refresh") === "1",
  );
  const [liveRefresh, setLiveRefresh] = useState(
    () => window.localStorage.getItem("livehub.live_refresh") === "1",
  );
  const fileInput = useRef<HTMLInputElement>(null);
  const markdownInput = useRef<HTMLInputElement>(null);
  const bundleInput = useRef<HTMLInputElement>(null);
  const syncPackInput = useRef<HTMLInputElement>(null);
  const titleInput = useRef<HTMLInputElement>(null);
  const searchInput = useRef<SearchBarHandle>(null);
  const experienceRef = useRef<HTMLDivElement>(null);
  const shortcutRef = useRef<HTMLDetailsElement>(null);

  useEffect(() => {
    const media = window.matchMedia?.("(prefers-color-scheme: light)");
    if (!media) return;
    const update = () => setSystemTheme(media.matches ? "light" : "dark");
    update();
    media.addEventListener("change", update);
    return () => media.removeEventListener("change", update);
  }, []);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    window.localStorage.setItem("livehub.theme", themeMode);
  }, [theme, themeMode]);

  useEffect(() => {
    document.documentElement.dataset.palette = palette;
    window.localStorage.setItem("livehub.palette", palette);
  }, [palette]);

  useEffect(() => {
    void listPlugins()
      .then((catalog) => setPluginCatalog(catalog))
      .catch(() => undefined);
  }, []);

  useEffect(() => {
    document.documentElement.dataset.density = density;
    window.localStorage.setItem("livehub.density", density);
  }, [density]);

  useEffect(() => {
    document.documentElement.dataset.liveliness = liveliness;
    window.localStorage.setItem("livehub.liveliness", liveliness);
  }, [liveliness]);

  useEffect(() => {
    if (!experienceOpen) return;
    const closeOnOutside = (event: PointerEvent) => {
      if (!experienceRef.current?.contains(event.target as Node)) {
        setExperienceOpen(false);
      }
    };
    const closeOnEscape = (event: KeyboardEvent) => {
      if (event.key === "Escape") setExperienceOpen(false);
    };
    document.addEventListener("pointerdown", closeOnOutside);
    document.addEventListener("keydown", closeOnEscape);
    return () => {
      document.removeEventListener("pointerdown", closeOnOutside);
      document.removeEventListener("keydown", closeOnEscape);
    };
  }, [experienceOpen]);

  useEffect(() => {
    const closeOnOutside = (event: PointerEvent) => {
      const details = shortcutRef.current;
      if (details?.open && !details.contains(event.target as Node)) {
        details.open = false;
      }
    };
    const closeOnEscape = (event: KeyboardEvent) => {
      if (event.key === "Escape") shortcutRef.current?.removeAttribute("open");
    };
    document.addEventListener("pointerdown", closeOnOutside);
    document.addEventListener("keydown", closeOnEscape);
    return () => {
      document.removeEventListener("pointerdown", closeOnOutside);
      document.removeEventListener("keydown", closeOnEscape);
    };
  }, []);

  useEffect(() => {
    window.localStorage.setItem("livehub.shortcuts", JSON.stringify(shortcuts));
  }, [shortcuts]);

  useEffect(() => {
    window.localStorage.setItem("livehub.sync.peer", peerUrl);
    window.localStorage.setItem("livehub.sync.token", peerToken);
    window.localStorage.setItem("livehub.sync.auto", autoSync ? "1" : "0");
    window.localStorage.setItem("livehub.sync.push", autoPush ? "1" : "0");
  }, [peerUrl, peerToken, autoSync, autoPush]);

  useEffect(() => {
    window.localStorage.setItem("livehub.auto_refresh", autoRefresh ? "1" : "0");
    if (!autoRefresh) return;
    const timer = window.setInterval(() => void refresh(view), 30_000);
    return () => window.clearInterval(timer);
  }, [autoRefresh, view]);

  useEffect(() => {
    window.localStorage.setItem("livehub.live_refresh", liveRefresh ? "1" : "0");
    if (!liveRefresh) return;
    const source = new EventSource("/api/events/stream");
    source.addEventListener("tick", () => void refresh(view));
    source.onerror = () => {
      // EventSource reconnects automatically; keep the UI quiet.
    };
    return () => source.close();
  }, [liveRefresh, view]);

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") {
        setPaletteOpen(false);
        setHistoryItem(null);
        return;
      }
      if (matchesShortcut(event, shortcuts.palette)) {
        event.preventDefault();
        setPaletteOpen((open) => !open);
        setPaletteQuery("");
      } else if (matchesShortcut(event, shortcuts.newItem)) {
        event.preventDefault();
        cancelEdit();
        window.setTimeout(() => titleInput.current?.focus(), 0);
      } else if (matchesShortcut(event, shortcuts.search)) {
        event.preventDefault();
        searchInput.current?.focus();
      } else if (matchesShortcut(event, shortcuts.theme)) {
        event.preventDefault();
        setThemeMode((current) =>
          current === "auto" ? "light" : current === "light" ? "dark" : "auto",
        );
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [shortcuts]);

  useEffect(() => {
    window.localStorage.setItem("livehub.layout", layout);
  }, [layout]);

  useEffect(() => {
    window.localStorage.setItem("livehub.board.group", groupBy);
  }, [groupBy]);

  useEffect(() => {
    window.localStorage.setItem(
      "livehub.board.columns",
      JSON.stringify(visibleColumns),
    );
  }, [visibleColumns]);

  useEffect(() => {
    void refresh(view);
  }, [view, sort, filterTag, filterCollection]);

  useEffect(() => {
    if (!filterCollection || !facets) return;
    if (
      !facets.collections.some(
        (facet) => facet.value === filterCollection && facet.count > 0,
      )
    ) {
      setFilterCollection("");
      setActiveViewId(null);
    }
  }, [filterCollection, facets]);

  async function refresh(currentView: View = view): Promise<void> {
    try {
      const [
        nextItems,
        nextEvents,
        nextStats,
        nextCollections,
        nextViews,
        nextBackups,
        nextDiagnostics,
        nextSyncStatus,
        nextFacets,
        nextAllFacets,
        nextPeers,
      ] = await Promise.all([
          listItems({
            lifecycle: currentView,
            tag: filterTag || undefined,
            collection: filterCollection || undefined,
            sort,
            limit: 100,
          }),
          recentEvents(RECENT_EVENT_LIMIT),
          getStats(),
          listCollections(),
          listViews(),
          listBackups(),
          getDiagnostics(),
          getSyncStatus().catch(() => null),
          getFacets(currentView).catch(() => null),
          getFacets("all").catch(() => null),
          listSyncPeers().catch(() => []),
        ]);
      setItems(nextItems);
      setEvents(nextEvents);
      setStats(nextStats);
      setCollectionsList(nextCollections);
      setViews(nextViews);
      setBackups(nextBackups);
      setDiagnostics(nextDiagnostics);
      setSyncStatus(nextSyncStatus);
      setFacets(nextFacets);
      setCollectionTotals(
        Object.fromEntries(
          (nextAllFacets?.collections ?? []).map((facet) => [facet.value, facet.count]),
        ),
      );
      setSyncPeers(Array.isArray(nextPeers) ? nextPeers : []);
      setBacklinksByItem({});
      clearSearchState();
      setAuditReport(null);
      setError(null);
      setStatus(`已连接 · ${nextStats.items} 条目 / ${nextStats.events} 事件`);
    } catch (err) {
      setError(asMessage(err));
      setStatus("连接失败");
    }
  }

  function clearSearchState() {
    setSearchResults([]);
    setSearchTotal(0);
    setSearchHasMore(false);
    setSearchCursor(null);
    setActiveQuery("");
  }

  function askConfirm(request: ConfirmRequest) {
    if (maintenanceOpen) setMaintenanceOpen(false);
    setConfirmRequest(request);
  }

  async function handleConfirm() {
    if (!confirmRequest) return;
    setConfirmBusy(true);
    try {
      await confirmRequest.action();
      setConfirmRequest(null);
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setConfirmBusy(false);
    }
  }

  function askPrompt(request: PromptRequest) {
    if (maintenanceOpen) setMaintenanceOpen(false);
    setPromptRequest(request);
  }

  async function handlePromptConfirm(value: string) {
    if (!promptRequest) return;
    setPromptBusy(true);
    try {
      await promptRequest.action(value);
      setPromptRequest(null);
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setPromptBusy(false);
    }
  }

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!title.trim()) {
      setError("标题不能为空。");
      return;
    }
    const closeDetailedAfterSave = detailedCaptureOpen;

    setBusy(true);
    setError(null);
    try {
      const nextBlocks = normalizeBlocks(editingBlocks);
      const blocks = { schema_version: 1, blocks: nextBlocks };
      const nextBody = blocksToMarkdown(nextBlocks);
      if (editing) {
        await updateItem(
          editing.id,
          title,
          nextBody,
          splitLabels(tagsText),
          splitLabels(collectionsText),
          editingRelations,
          blocks,
          editing.version,
        );
        setStatus("已更新条目");
        notify("已更新条目");
      } else {
        const created = await createItem(title, nextBody, blocks);
        const tags = splitLabels(tagsText);
        const collections = splitLabels(collectionsText);
        if (tags.length > 0 || collections.length > 0 || editingRelations.length > 0) {
          await updateItem(
            created.id,
            title,
            nextBody,
            tags,
            collections,
            editingRelations,
            blocks,
            created.version,
          );
        }
        setStatus("已创建条目");
        notify("已创建条目");
      }
      setTitle("");
      setBody("");
      setTagsText("");
      setCollectionsText("");
      setEditingRelations([]);
      setEditingBlocks([emptyBlock()]);
      setEditing(null);
      setQuery("");
      if (closeDetailedAfterSave) {
        setDetailedCaptureOpen(false);
      }
      await refresh();
      window.requestAnimationFrame(() => titleInput.current?.focus());
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function runSearch(term: string) {
    const trimmed = term.trim();
    if (!trimmed) {
      await refresh(view);
      return;
    }

    setBusy(true);
    setError(null);
    setQuery(trimmed);
    const filters: string[] = [];
    if (filterTag) filters.push(`tag:${filterTag}`);
    if (filterCollection) {
      filters.push(`collection:${filterCollection}`);
    }
    const effective = filters.length
      ? `${trimmed} AND ${filters.join(" AND ")}`
      : trimmed;
    try {
      const page = await searchPage(effective, view, null, PAGE_SIZE, sort);
      setSearchResults(page.items);
      setSearchTotal(page.total);
      setSearchHasMore(page.has_more);
      setSearchCursor(page.next_cursor);
      setActiveQuery(trimmed);
      setStatus(`搜索 “${trimmed}” · ${page.total} 条`);
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function handleLoadMore() {
    if (!activeQuery || !searchCursor || busy) {
      return;
    }

    setBusy(true);
    setError(null);
    try {
      const page = await searchPage(activeQuery, view, searchCursor, PAGE_SIZE, sort);
      setSearchResults((previous) => [...previous, ...page.items]);
      setSearchTotal(page.total);
      setSearchHasMore(page.has_more);
      setSearchCursor(page.next_cursor);
      setStatus(`搜索 “${activeQuery}” · ${page.total} 条`);
    } catch (err) {
      const message = asMessage(err);
      if (message.includes("cursor")) {
        clearSearchState();
        setStatus("搜索索引已更新，请重新搜索");
      } else {
        setError(message);
      }
    } finally {
      setBusy(false);
    }
  }

  async function handleVerifyAudit() {
    setAuditBusy(true);
    setError(null);
    try {
      const report = await verifyAudit();
      setAuditReport(report);
      setStatus(
        report.valid
          ? `审计链完整 · ${report.checked} 事件`
          : `审计链异常 · ${report.errors.length} 个问题`,
      );
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setAuditBusy(false);
    }
  }

  async function handleCreateCheckpoint() {
    setCheckpointBusy(true);
    setError(null);
    try {
      const checkpoint = await createCheckpoint("created from web UI");
      downloadJson(
        `livehub-checkpoint-${checkpoint.head_seq}.json`,
        checkpoint,
      );
      setStatus(
        `已创建审计锚点 #${checkpoint.head_seq} · ${shortHash(checkpoint.checkpoint_hash)}`,
      );
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setCheckpointBusy(false);
    }
  }

  async function handleCreateCollection(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!newCollection.trim()) {
      return;
    }
    setBusy(true);
    setError(null);
    setCollectionError(null);
    try {
      const collection = await createCollection(newCollection.trim());
      setNewCollection("");
      setCollectionError(null);
      await refresh();
      setStatus(`已创建集合 “${collection.name}”`);
      notify(`已创建集合 “${collection.name}”`);
    } catch (err) {
      const message = asMessage(err);
      if (message.includes("collection already exists")) {
        setCollectionError("该集合名称已存在，请换一个名称。");
      } else {
        setError(message);
      }
    } finally {
      setBusy(false);
    }
  }

  function handleRenameCollection(collection: Collection) {
    askPrompt({
      title: "重命名集合",
      message: `当前名称：“${collection.name}”`,
      label: "新名称",
      defaultValue: collection.name,
      confirmLabel: "保存名称",
      action: (value) => performRenameCollection(collection, value),
    });
  }

  async function performRenameCollection(collection: Collection, rawName: string) {
    const name = rawName.trim();
    if (!name || name === collection.name) {
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await renameCollection(collection.id, name);
      await refresh();
      setStatus(`集合已重命名为 “${name}”`);
    } catch (err) {
      const message = asMessage(err);
      setError(
        message.includes("collection already exists")
          ? "该集合名称已存在，请换一个名称。"
          : message,
      );
    } finally {
      setBusy(false);
    }
  }

  async function handleDeleteCollection(collection: Collection, confirmed = false) {
    if (!confirmed) {
      askConfirm({
        title: "删除集合？",
        message: `“${collection.name}”会从所有条目上移除，但条目本身会保留。`,
        confirmLabel: "删除集合",
        action: () => handleDeleteCollection(collection, true),
      });
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await deleteCollection(collection.id);
      await refresh();
      setStatus(`已删除集合 “${collection.name}”`);
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setBusy(false);
    }
  }

  function handleSaveView() {
    askPrompt({
      title: "保存当前视图",
      message: "保存当前查询、筛选、排序与布局，方便以后快速恢复。",
      label: "视图名称",
      defaultValue: "我的视图",
      confirmLabel: "保存视图",
      action: (value) => performSaveView(value),
    });
  }

  async function performSaveView(rawName: string) {
    const name = rawName.trim();
    if (!name) {
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const created = await createView({
        name,
        query: activeQuery || query,
        lifecycle: view === "all" ? undefined : view,
        tag: filterTag || undefined,
        collection: filterCollection || undefined,
        sort,
        layout,
        columns: JSON.stringify(visibleColumns),
      });
      setViews((previous) => [...previous, created]);
      setActiveViewId(created.id);
      setStatus(`已保存视图 “${created.name}”`);
      notify(`已保存视图 “${created.name}”`);
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function handleDeleteView(confirmed = false) {
    if (!activeViewId) {
      return;
    }
    const view = views.find((candidate) => candidate.id === activeViewId);
    if (!view) {
      return;
    }
    if (!confirmed) {
      askConfirm({
        title: "删除视图？",
        message: `“${view.name}”的保存筛选和排序会被移除，条目不受影响。`,
        confirmLabel: "删除视图",
        action: () => handleDeleteView(true),
      });
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await deleteView(activeViewId);
      setActiveViewId(null);
      setViews((previous) => previous.filter((candidate) => candidate.id !== activeViewId));
      setStatus(`已删除视图 “${view.name}”`);
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setBusy(false);
    }
  }

  function applyView(id: string) {
    const selected = views.find((candidate) => candidate.id === id);
    if (!selected) {
      setActiveViewId(null);
      return;
    }
    setActiveViewId(selected.id);
    setQuery(selected.query);
    setView(selected.lifecycle ?? "all");
    setSort(selected.sort);
    if (selected.layout === "list" || selected.layout === "table" || selected.layout === "board") {
      setLayout(selected.layout);
    }
    if (selected.columns) {
      try {
        const parsed = JSON.parse(selected.columns);
        if (Array.isArray(parsed) && parsed.length > 0) {
          setVisibleColumns(
            parsed.filter((value) =>
              ["active", "archived", "trashed"].includes(value),
            ),
          );
        }
      } catch {
        // keep current columns
      }
    }
    setFilterTag(selected.tag ?? "");
    setFilterCollection(selected.collection ?? "");
    setStatus(`已应用视图 “${selected.name}”`);
  }

  async function handleOpenHistory(item: Item) {
    setHistoryItem(item);
    setHistoryBusy(true);
    setError(null);
    try {
      setHistoryVersions(await itemHistory(item.id));
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setHistoryBusy(false);
    }
  }

  async function handleRestoreVersion(version: number, confirmed = false) {
    if (!historyItem) {
      return;
    }
    if (!confirmed) {
      askConfirm({
        title: `恢复到 v${version}？`,
        message: "当前内容会作为一个新版本保留，不会丢失。",
        confirmLabel: "恢复此版本",
        action: () => handleRestoreVersion(version, true),
      });
      return;
    }
    setHistoryBusy(true);
    setError(null);
    try {
      await restoreItemVersion(historyItem.id, version);
      await refresh(view);
      setHistoryItem(null);
      setHistoryVersions([]);
      setStatus(`已恢复到 v${version}`);
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setHistoryBusy(false);
    }
  }

  async function handleUndo() {
    if (!historyItem) {
      return;
    }
    setHistoryBusy(true);
    setError(null);
    try {
      await undoItem(historyItem.id);
      await refresh(view);
      setHistoryItem(null);
      setHistoryVersions([]);
      setStatus(`已撤销 “${historyItem.title}” 到上一版`);
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setHistoryBusy(false);
    }
  }

  function newItem() {
    setEditing(null);
    setTitle("");
    setBody("");
    setTagsText("");
    setCollectionsText("");
    setEditingRelations([]);
    setEditingBlocks([emptyBlock()]);
    document.querySelector<HTMLInputElement>("#title")?.focus();
  }

  async function handleCreateBackup() {
    setBackupBusy(true);
    setError(null);
    try {
      const backup = await createBackup(10);
      await refresh(view);
      setStatus(`已创建备份 ${backup.name}`);
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setBackupBusy(false);
    }
  }

  async function handleInspectBackup(name: string) {
    setManifestBusy(true);
    setError(null);
    try {
      setManifest(await inspectBackup(name));
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setManifestBusy(false);
    }
  }

  async function handleRestoreBackup(
    name: string,
    replace = false,
    merge = false,
    overwriteConflicts = false,
    planToken?: string,
    confirmed = false,
  ) {
    const message = replace
      ? `用备份 ${name} 覆盖当前 vault？\n\n会先自动创建 pre_restore 备份，但当前数据会从主库移除。`
      : merge
        ? overwriteConflicts
          ? `从备份 ${name} 合并并覆盖同 ID 条目？\n\n会以快照内容生成新版本；会先创建 pre_restore 备份。`
          : `从备份 ${name} 合并缺失条目？\n\n不会覆盖现有条目；会先创建 pre_restore 备份。`
        : `从备份 ${name} 恢复？仅空 vault 可用。`;
    if (!confirmed) {
      askConfirm({
        title: "确认恢复备份",
        message,
        confirmLabel: replace ? "覆盖恢复" : merge ? "开始合并" : "开始恢复",
        action: () =>
          handleRestoreBackup(name, replace, merge, overwriteConflicts, planToken, true),
      });
      return;
    }
    setBackupBusy(true);
    setError(null);
    try {
      const report = await restoreBackup(
        name,
        replace,
        merge,
        overwriteConflicts,
        planToken,
      );
      await refresh(view);
      const pre = report.pre_backup ? `；pre_restore=${report.pre_backup}` : "";
      setStatus(
        report.merged
          ? `已合并：新增 ${report.added} / 更新 ${report.updated} / 跳过 ${report.skipped}${pre}`
          : `已恢复 ${report.items} 条目 / ${report.events} 事件${pre}`,
      );
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setBackupBusy(false);
    }
  }

  function handleFetchRss() {
    askPrompt({
      title: "导入 RSS / Atom",
      message: "抓取订阅源并批量导入条目。",
      label: "订阅地址",
      placeholder: "https://example.com/feed.xml",
      inputType: "url",
      confirmLabel: "开始导入",
      action: (value) => performFetchRss(value),
    });
  }

  async function performFetchRss(rawUrl: string) {
    const url = rawUrl.trim();
    if (!url) return;
    setBusy(true);
    setError(null);
    try {
      const { entries } = await fetchRss(url);
      if (entries.length === 0) {
        setStatus("RSS 没有条目");
        return;
      }
      const result = await bulkImportItems(entries);
      await refresh(view);
      setStatus(`RSS 导入 ${result.imported} 条`);
      notify(`RSS 导入 ${result.imported} 条`);
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function importMarkdownFiles(files: File[]) {
    if (files.length === 0) return;
    setImportingMarkdown(true);
    setError(null);
    try {
      const entries = await Promise.all(
        files.map(async (file) => {
          const body = await file.text();
          const heading = body.match(/^#\s+(.+)$/m)?.[1]?.trim();
          const title = heading || file.name.replace(/\.[^.]+$/, "");
          return { title, body };
        }),
      );
      let imported = 0;
      for (let index = 0; index < entries.length; index += 100) {
        const chunk = entries.slice(index, index + 100);
        const result = await bulkImportItems(chunk);
        imported += result.imported;
      }
      await refresh(view);
      setStatus(`已导入 ${imported} 条 Markdown`);
      notify(`已导入 ${imported} 条 Markdown`);
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setImportingMarkdown(false);
    }
  }

  async function handleImportMarkdown(event: ChangeEvent<HTMLInputElement>) {
    const files = Array.from(event.target.files ?? []);
    event.target.value = "";
    await importMarkdownFiles(files);
  }

  async function handleCancelRebuild() {
    try {
      await cancelRebuildSearch();
      setStatus("已请求取消索引重建");
    } catch (err) {
      setError(asMessage(err));
    }
  }

  async function handleRebuildSearch() {
    setRebuildBusy(true);
    setError(null);
    try {
      let status = await startRebuildSearch();
      while (status.running) {
        setStatus(`索引重建中：${status.progress}%`);
        await new Promise((resolve) => window.setTimeout(resolve, 500));
        status = await getRebuildStatus();
      }
      if (status.error) {
        setError(`索引重建失败：${status.error}`);
      } else {
        setStatus(`索引重建完成：${status.total} 条`);
      }
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setRebuildBusy(false);
    }
  }

  async function handleGcAssets() {
    setGcBusy(true);
    setError(null);
    try {
      const result = await gcAssets();
      await refresh(view);
      setStatus(`已清理 ${result.removed} 个未引用资产`);
      notify(`已清理 ${result.removed} 个未引用资产`);
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setGcBusy(false);
    }
  }

  async function handleUploadAssets(files: File[]) {
    if (files.length === 0) return;
    setUploading(true);
    setError(null);
    const nextBlocks = [...editingBlocks];
    let uploaded = 0;
    try {
      for (const file of files) {
        const asset = await uploadAsset(file);
        const block = emptyBlock(asset.mime.startsWith("image/") ? "image" : "attachment");
        if (block.kind === "image") {
          block.data = {
            type: "image",
            src: asset.url,
            alt: asset.name,
            caption: "",
          };
        } else {
          block.data = {
            type: "attachment",
            name: asset.name,
            path: asset.url,
            mime: asset.mime,
            size: asset.size,
          };
        }
        nextBlocks.push(block);
        uploaded += 1;
      }
      setEditingBlocks(nextBlocks);
      setBody(blocksToMarkdown(nextBlocks));
      setStatus(`已插入 ${uploaded} 个附件`);
    } catch (err) {
      if (uploaded > 0) {
        setEditingBlocks(nextBlocks);
        setBody(blocksToMarkdown(nextBlocks));
      }
      setError(asMessage(err));
    } finally {
      setUploading(false);
    }
  }

  async function handleLoadBacklinks(itemId: string) {
    setBacklinkBusy(itemId);
    setError(null);
    try {
      const backlinks = await listBacklinks(itemId);
      setBacklinksByItem((previous) => ({ ...previous, [itemId]: backlinks }));
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setBacklinkBusy(null);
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

  async function handleImportAssetBundle(event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0];
    event.target.value = "";
    if (!file) {
      return;
    }
    if (/\.age$/i.test(file.name)) {
      askPrompt({
        title: "解密资产包",
        message: `“${file.name}”需要口令才能导入。`,
        label: "资产包口令",
        inputType: "password",
        confirmLabel: "解密并导入",
        action: (passphrase) => performImportAssetBundle(file, passphrase),
      });
      return;
    }
    await performImportAssetBundle(file, undefined);
  }

  async function performImportAssetBundle(file: File, passphrase?: string) {
    if (passphrase === "") {
      setError("已取消：需要口令");
      return;
    }
    setBundleImporting(true);
    setError(null);
    try {
      const result = await importAssetBundle(file, passphrase);
      await refresh(view);
      setStatus(`已导入 ${result.imported} 个资产`);
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setBundleImporting(false);
    }
  }

  function handleSavePeer() {
    if (!peerUrl || !peerToken) {
      setError("需要 peer URL 与 token");
      return;
    }
    askPrompt({
      title: "保存同步 peer",
      message: "给这个 peer 起一个本机可见的名称。",
      label: "名称",
      defaultValue: "peer",
      confirmLabel: "保存 peer",
      action: (value) => performSavePeer(value),
    });
  }

  async function performSavePeer(rawName: string) {
    const name = rawName.trim();
    if (!name) return;
    setSyncBusy(true);
    try {
      const saved = await saveSyncPeer({ name: name.trim(), url: peerUrl, token: peerToken });
      setSelectedPeerId(saved.id);
      setSyncPeers(await listSyncPeers());
      setStatus("已保存 peer");
      toast("已保存 peer", { duration: 2500 });
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setSyncBusy(false);
    }
  }

  async function handleDeletePeer(id: string, confirmed = false) {
    if (!confirmed) {
      askConfirm({
        title: "删除同步 peer？",
        message: "只会移除本机保存的 peer 配置，不会删除远端数据。",
        confirmLabel: "删除 peer",
        action: () => handleDeletePeer(id, true),
      });
      return;
    }
    try {
      await deleteSyncPeer(id);
      setSyncPeers(await listSyncPeers());
    } catch (err) {
      setError(asMessage(err));
    }
  }

  async function handlePushPeer(id: string) {
    setSyncBusy(true);
    setError(null);
    try {
      const report = await pushSyncPeer(id);
      setSyncReport(report);
      setStatus(`已推送到 peer：${report.applied_streams} stream`);
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setSyncBusy(false);
    }
  }

  async function handlePullSync() {
    if (!peerUrl || !peerToken) {
      setError("需要 peer URL 与 token");
      return;
    }
    setSyncBusy(true);
    setError(null);
    try {
      const report = await pullSync(peerUrl, peerToken, 0, "fields", selectedPeerId || undefined);
      setSyncReport(report);
      await refresh(view);
      setStatus(`已从 peer 拉取：${report.applied_streams} stream`);
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setSyncBusy(false);
    }
  }

  useEffect(() => {
    if (!autoSync || !peerUrl || !peerToken) return;
    let cancelled = false;
    let failures = 0;
    let timer = 0;
    const schedule = () => {
      const delay = Math.min(300_000, 60_000 * 2 ** failures);
      timer = window.setTimeout(run, delay);
    };
    const run = async () => {
      try {
        const report = await pullSync(peerUrl, peerToken, 0, "fields", selectedPeerId || undefined);
        if (cancelled) return;
        failures = 0;
        if (report.applied_streams > 0) {
          await refresh(view);
          setStatus(`自动同步：应用 ${report.applied_streams} stream`);
        }
      } catch (err) {
        if (cancelled) return;
        failures += 1;
        const delay = Math.min(300_000, 60_000 * 2 ** failures);
        setError(`自动同步失败：${asMessage(err)}；${Math.round(delay / 1000)}s 后重试`);
      } finally {
        if (!cancelled) schedule();
      }
    };
    timer = window.setTimeout(run, 60_000);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [autoSync, peerUrl, peerToken, view]);

  useEffect(() => {
    if (!autoPush || !selectedPeerId) return;
    let cancelled = false;
    let failures = 0;
    let timer = 0;
    const run = async () => {
      try {
        const report = await pushSyncPeer(selectedPeerId);
        if (cancelled) return;
        failures = 0;
        if (report.applied_streams > 0) {
          await refresh(view);
          setStatus(`自动推送：${report.applied_streams} stream`);
        }
      } catch (err) {
        if (cancelled) return;
        failures += 1;
        setError(`自动推送失败：${asMessage(err)}`);
      } finally {
        if (!cancelled) {
          timer = window.setTimeout(
            run,
            Math.min(300_000, 60_000 * 2 ** failures),
          );
        }
      }
    };
    timer = window.setTimeout(run, 60_000);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [autoPush, selectedPeerId, view]);

  async function handleApplyFieldChoices() {
    if (!lastSyncPack) return;
    const choices = Object.entries(fieldChoices).flatMap(([streamId, fields]) =>
      Object.entries(fields).map(([field, side]) => ({
        stream_id: streamId,
        field,
        side,
      })),
    );
    if (choices.length === 0) {
      setError("还没有选择字段");
      return;
    }
    setSyncBusy(true);
    try {
      const report = await applySyncPack(lastSyncPack, "fields", choices);
      setSyncReport(report);
      await refresh(view);
      setStatus(`字段选择已应用：${report.resolved_conflicts} stream`);
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setSyncBusy(false);
    }
  }

  async function handleExportSyncPack() {
    setSyncBusy(true);
    setError(null);
    try {
      const pack = await exportSyncPack(0);
      const blob = new Blob([JSON.stringify(pack, null, 2)], {
        type: "application/json",
      });
      const url = URL.createObjectURL(blob);
      const anchor = document.createElement("a");
      anchor.href = url;
      anchor.download = `livehub-sync-${pack.from_seq}-${pack.to_seq}.json`;
      anchor.click();
      URL.revokeObjectURL(url);
      setStatus(`已导出同步包 ${pack.from_seq}..${pack.to_seq}`);
      notify(`已导出同步包 ${pack.from_seq}..${pack.to_seq}`);
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setSyncBusy(false);
    }
  }

  async function handleImportSyncPack(event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0];
    event.target.value = "";
    if (!file) return;
    setSyncBusy(true);
    setError(null);
    try {
      const pack = JSON.parse(await file.text()) as SyncPack;
      setLastSyncPack(pack);
      setFieldChoices({});
      const report = await applySyncPack(pack, "fields");
      setSyncReport(report);
      await refresh(view);
      setStatus(
        `同步完成：应用 ${report.applied_streams} stream / 冲突 ${report.conflicted_streams}`,
      );
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setSyncBusy(false);
    }
  }

  async function handleRotateSessionKey(confirmed = false) {
    if (!confirmed) {
      askConfirm({
        title: "轮换本地会话密钥？",
        message: "当前 CLI/脚本里的 token 会立即失效；页面会重新建立会话。",
        confirmLabel: "轮换密钥",
        action: () => handleRotateSessionKey(true),
      });
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await rotateSessionKey();
      window.location.reload();
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setBusy(false);
    }
  }

  function handleExportEncryptedBundle() {
    askPrompt({
      title: "导出加密资产包",
      message: "口令至少 8 位；请自行保存，丢失后无法解密。",
      label: "口令",
      inputType: "password",
      confirmLabel: "导出加密包",
      action: (passphrase) => performExportEncryptedBundle(passphrase),
    });
  }

  async function performExportEncryptedBundle(passphrase: string) {
    if (passphrase.length < 8) {
      setError("口令至少 8 位");
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const blob = await exportEncryptedBundle(passphrase);
      const url = URL.createObjectURL(blob);
      const anchor = document.createElement("a");
      anchor.href = url;
      anchor.download = "livehub-assets.tar.age";
      anchor.click();
      URL.revokeObjectURL(url);
      setStatus("已导出加密资产包");
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function handleExportAssetBundle() {
    setBusy(true);
    setError(null);
    try {
      await ensureSession();
      window.location.assign("/api/assets/bundle");
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function handleExport() {
    setBusy(true);
    setError(null);
    try {
      await ensureSession();
      window.location.assign("/api/export");
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setBusy(false);
    }
  }

  function startEdit(item: Item) {
    setEditing(item);
    setTitle(item.title);
    setBody(item.body);
    setTagsText(item.tags.join(", "));
    setCollectionsText(item.collections.join(", "));
    setEditingRelations(item.relations);
    setEditingBlocks(
      normalizeBlocks(
        normalizeMediaBlocks(
          item.blocks?.blocks?.length
            ? item.blocks.blocks
            : toBlockDocument(item.body).blocks,
        ),
      ),
    );
    setRelationTarget("");
    setRelationPredicate("related_to");
    setError(null);
  }

  function cancelEdit() {
    setEditing(null);
    setTitle("");
    setBody("");
    setTagsText("");
    setCollectionsText("");
    setEditingRelations([]);
    setEditingBlocks([emptyBlock()]);
  }

  function requestCancelEdit() {
    askConfirm({
      title: "取消编辑？",
      message: "未保存的修改会丢失。",
      confirmLabel: "取消编辑",
      cancelLabel: "继续编辑",
      action: cancelEdit,
    });
  }

  function addRelation() {
    const predicate = relationPredicate.trim();
    if (!relationTarget || !predicate) {
      return;
    }
    if (
      editingRelations.some(
        (relation) =>
          relation.target_id === relationTarget &&
          relation.predicate === predicate,
      )
    ) {
      return;
    }
    setEditingRelations((previous) => [
      ...previous,
      { predicate, target_id: relationTarget },
    ]);
    setRelationTarget("");
  }

  function removeRelation(index: number) {
    setEditingRelations((previous) =>
      previous.filter((_, current) => current !== index),
    );
  }

  function itemLabel(id: string): string {
    const found =
      items.find((item) => item.id === id) ??
      searchResults.find((entry) => entry.item.id === id)?.item;
    return found?.title ?? `${id.slice(0, 10)}…`;
  }

  async function handleLifecycle(
    item: Item,
    action: "archive" | "trash" | "restore",
    confirmed = false,
  ): Promise<void> {
    if (action === "trash" && !confirmed) {
      askConfirm({
        title: "移入回收站？",
        message: `“${item.title}”会被移入回收站，之后仍可恢复。`,
        confirmLabel: "移入回收站",
        action: () => handleLifecycle(item, "trash", true),
      });
      return;
    }

    setBusy(true);
    setError(null);
    try {
      if (action === "archive") {
        await archiveItem(item.id, item.version);
        setStatus("已归档");
      } else if (action === "trash") {
        await trashItem(item.id, item.version);
        setStatus("已移入回收站");
      } else {
        await restoreItem(item.id, item.version);
        setStatus("已恢复");
      }
      if (editing?.id === item.id) {
        cancelEdit();
      }
      await refresh();
    } catch (err) {
      setError(asMessage(err));
    } finally {
      setBusy(false);
    }
  }

  function changeView(next: View) {
    setView(next);
    setQuery("");
    setEditing(null);
    clearSearchState();
  }

  const displayItems: SearchPageItem[] = activeQuery
    ? searchResults
    : items.map((item) => ({ item, score: 0, highlights: [] }));
  const lifecycleCounts = new Map(
    (facets?.lifecycle ?? []).map((facet) => [facet.value, facet.count]),
  );
  const allLifecycleCount = (facets?.lifecycle ?? []).reduce(
    (total, facet) => total + facet.count,
    0,
  );
  const tagCounts = new Map((facets?.tags ?? []).map((facet) => [facet.value, facet.count]));
  const tagOptions = [
    { value: "__all", label: "全部标签" },
    ...(facets?.tags ?? []).map((facet) => ({
      value: facet.value,
      label: `#${facet.value} (${facet.count})`,
    })),
    ...(filterTag && !tagCounts.has(filterTag)
      ? [{ value: filterTag, label: filterTag }]
      : []),
  ];
  const collectionOptions = [
    { value: "__all", label: "全部集合" },
    ...(facets?.collections ?? [])
      .filter((facet) => facet.count > 0)
      .map((facet) => ({
        value: facet.value,
        label: `${facet.value} (${facet.count})`,
      })),
  ];
  const hasActiveFilters = Boolean(filterTag || filterCollection);
  const clearFilters = () => {
    setFilterTag("");
    setFilterCollection("");
    setActiveViewId(null);
  };

  const boardGroupValues = Array.from(
    new Set(
      displayItems.flatMap(({ item }) =>
        groupBy === "tag" ? item.tags : item.collections,
      ),
    ),
  ).sort((a, b) => a.localeCompare(b));
  const boardGroupColumns = [
    ...(displayItems.some(
      ({ item }) =>
        (groupBy === "tag" ? item.tags : item.collections).length === 0,
    )
      ? [{ id: "未分类", label: "未分类" }]
      : []),
    ...boardGroupValues.map((value) => ({
      id: value,
      label: groupBy === "tag" ? `#${value}` : value,
    })),
  ];
  const allBoardGroupIds = boardGroupColumns.map((column) => column.id);
  const isGroupColumnVisible = (id: string) =>
    visibleGroupColumns.length === 0 || visibleGroupColumns.includes(id);
  const toggleGroupColumn = (id: string, checked: boolean) => {
    const current =
      visibleGroupColumns.length === 0 ? allBoardGroupIds : visibleGroupColumns;
    const next = checked
      ? [...new Set([...current, id])]
      : current.filter((value) => value !== id);
    if (next.length > 0) setVisibleGroupColumns(next);
  };

  const paletteCommands: PaletteCommand[] = [
    { label: "新建条目", key: "N", run: newItem },
    {
      label: "聚焦搜索",
      key: "/",
      run: () => document.querySelector<HTMLInputElement>("#search")?.focus(),
    },
    { label: "保存当前视图", key: "S", run: () => void handleSaveView() },
    { label: "校验审计链", key: "A", run: () => void handleVerifyAudit() },
    { label: "创建审计锚点", key: "C", run: () => void handleCreateCheckpoint() },
    { label: "导出快照", key: "E", run: () => void handleExport() },
    {
      label: "切换主题",
      key: "T",
      run: cycleTheme,
    },
  ];

  function notify(message: string) {
    toast(message, { duration: 2500 });
  }

  function cycleTheme() {
    setThemeMode((current) =>
      current === "auto" ? "light" : current === "light" ? "dark" : "auto",
    );
  }

  const themeModeLabel =
    themeMode === "auto" ? "自动" : themeMode === "light" ? "浅色" : "深色";
  const paletteLabel =
    PALETTE_OPTIONS.find((option) => option.value === palette)?.label ?? "LiveHub";
  const providerTheme =
    palette === "livehub" ? theme : (`${palette}_${theme}` as string);

  function openPluginView(plugin: PluginManifest, view: PluginView) {
    setPluginDialog({ plugin, view });
    setPluginReport(null);
    setPluginError(null);
    setPluginTab("report");
  }

  async function runPluginScan() {
    if (!pluginDialog) return;
    const actionId =
      pluginDialog.view.action ?? pluginDialog.plugin.actions[0]?.id;
    if (!actionId) {
      setPluginError("插件没有可执行的动作。");
      return;
    }
    setPluginBusy(true);
    setPluginError(null);
    try {
      const response = await runPluginActionRequest<ChromeBookmarkScanReport>(
        pluginDialog.plugin.id,
        actionId,
      );
      setPluginReport(response.result);
    } catch (err) {
      setPluginError(asMessage(err));
    } finally {
      setPluginBusy(false);
    }
  }

  const renderCaptureForm = (showMetadata: boolean) => (
    <>
          {editing ? (
            <div className="editing-note">
              <span>正在编辑 v{editing.version}</span>
              <div className="editing-note-actions">
                <button
                  type="submit"
                  form="capture-form"
                  className="small primary"
                  disabled={busy}
                >
                  保存修改
                </button>
                <button
                  type="button"
                  className="small danger-fill"
                  onClick={requestCancelEdit}
                >
                  取消编辑
                </button>
              </div>
            </div>
          ) : null}
          <form
            id="capture-form"
            onSubmit={handleSubmit}
            className="stack capture-form"
            onKeyDown={(event) => {
              if (
                (event.metaKey || event.ctrlKey) &&
                event.key === "Enter"
              ) {
                event.preventDefault();
                event.currentTarget.requestSubmit();
              }
            }}
          >
            <div className="capture-label-row">
              <label htmlFor="title">标题</label>
              <span>必填</span>
            </div>
            <input
              id="title"
              ref={titleInput}
              className="capture-title"
              value={title}
              onChange={(event) => setTitle(event.target.value)}
              placeholder="今天要记住什么？"
              maxLength={2000}
              autoFocus
            />
            <div className="capture-label-row">
              <label>内容</label>
              <span>块编辑器</span>
            </div>
            <div className="capture-editor">
            <BlockEditor
              key={editing?.id ?? "new"}
              blocks={editingBlocks}
              onChange={(nextBlocks, markdown) => {
                setEditingBlocks(nextBlocks);
                setBody(markdown || blocksToMarkdown(nextBlocks));
              }}
              onPromptLink={(apply) =>
                askPrompt({
                  title: "插入链接",
                  label: "链接地址",
                  placeholder: "https://example.com",
                  inputType: "url",
                  confirmLabel: "插入链接",
                  action: (value) => {
                    apply(value);
                  },
                })
              }
            />
            </div>
            <label
              className={`file-drop${uploading ? " is-uploading" : ""}`}
              htmlFor="asset"
              onDragOver={(event) => event.preventDefault()}
              onDrop={(event) => {
                event.preventDefault();
                void handleUploadAssets(Array.from(event.dataTransfer.files));
              }}
            >
              <input
                id="asset"
                type="file"
                multiple
                onChange={(event) => {
                  const files = Array.from(event.target.files ?? []);
                  event.target.value = "";
                  void handleUploadAssets(files);
                }}
                disabled={uploading}
              />
              <span className="file-drop-icon" aria-hidden="true">＋</span>
              <span className="file-drop-copy">
                <strong>{uploading ? "上传中…" : "添加图片 / 附件"}</strong>
                <small>可多选或拖入；图片会显示预览</small>
              </span>
            </label>
            {showMetadata ? (
              <>
                <label htmlFor="tags">标签（逗号分隔）</label>
                <input
                  id="tags"
                  value={tagsText}
                  onChange={(event) => setTagsText(event.target.value)}
                  placeholder="rust, local-first"
                />
                <label htmlFor="collections">集合（逗号分隔）</label>
                <CollectionPicker
                  id="collections"
                  value={collectionsText}
                  options={collectionsList}
                  onChange={setCollectionsText}
                />
                <label>关系</label>
                <div className="relation-editor">
                  {editingRelations.length === 0 ? (
                    <p className="hint">还没有出边关系。</p>
                  ) : (
                    <div className="meta-chips">
                      {editingRelations.map((relation, index) => (
                        <button
                          type="button"
                          className="chip removable"
                          key={`${relation.predicate}-${relation.target_id}`}
                          onClick={() => removeRelation(index)}
                          title="移除关系"
                        >
                          {relation.predicate} → {itemLabel(relation.target_id)} ×
                        </button>
                      ))}
                    </div>
                  )}
                  <div className="relation-add">
                    <select
                      value={relationTarget}
                      onChange={(event) => setRelationTarget(event.target.value)}
                      aria-label="关系目标"
                    >
                      <option value="">选择目标…</option>
                      {items
                        .filter((candidate) => candidate.id !== editing?.id)
                        .map((candidate) => (
                          <option key={candidate.id} value={candidate.id}>
                            {candidate.title}
                          </option>
                        ))}
                    </select>
                    <input
                      value={relationPredicate}
                      onChange={(event) =>
                        setRelationPredicate(event.target.value)
                      }
                      placeholder="predicate"
                      aria-label="关系谓词"
                    />
                    <button
                      type="button"
                      className="small"
                      onClick={addRelation}
                      disabled={!relationTarget || !relationPredicate.trim()}
                    >
                      添加
                    </button>
                  </div>
                </div>
              </>
            ) : null}
            <div className="capture-actions">
              <button type="submit" className="primary capture-submit" disabled={busy}>
                {busy ? "保存中…" : editing ? "保存修改" : "保存条目"}
              </button>
              {editing ? (
                <button
                  type="button"
                  className="danger-fill capture-cancel"
                  onClick={requestCancelEdit}
                  disabled={busy}
                >
                  取消编辑
                </button>
              ) : null}
            </div>
          </form>
    </>
  );

  return (
    <TamaguiProvider config={config} defaultTheme={providerTheme}>
      <div
        className={`app-shell${dragActive ? " drag-active" : ""}`}
      onDragOver={(event) => {
        if (event.dataTransfer.types.includes("Files")) {
          event.preventDefault();
          setDragActive(true);
        }
      }}
      onDragLeave={(event) => {
        if (event.currentTarget === event.target) setDragActive(false);
      }}
      onDrop={(event) => {
        event.preventDefault();
        setDragActive(false);
        const files = Array.from(event.dataTransfer.files).filter((file) =>
          /\.(md|markdown|txt)$/i.test(file.name),
        );
        if (files.length > 0) void importMarkdownFiles(files);
      }}
    >
      {dragActive ? (
        <div className="drop-overlay">
          松开以导入 Markdown / 文本文件
        </div>
      ) : null}
      <header className="topbar">
        <Brand
          name="LiveHub"
          subtitle="local-first information hub · P1.95"
        />
        <div className="topbar-meta">
          <div className="topbar-control experience-control" ref={experienceRef}>
            <span>体验</span>
            <button
              type="button"
              className="experience-trigger"
              aria-haspopup="dialog"
              aria-expanded={experienceOpen}
              onClick={() => setExperienceOpen((open) => !open)}
            >
              <span>{themeModeLabel}</span>
              <span className="experience-separator" aria-hidden="true">·</span>
              <span>{paletteLabel}</span>
              <span className="experience-separator" aria-hidden="true">·</span>
              <span>{density === "comfortable" ? "舒适" : "紧凑"}</span>
              <span className="experience-separator" aria-hidden="true">·</span>
              <span>{liveliness === "calm" ? "安静" : "活泼"}</span>
              <span className="experience-chevron" aria-hidden="true">▾</span>
            </button>
            {experienceOpen ? (
              <div className="experience-panel" role="dialog" aria-label="体验设置">
                <fieldset className="experience-group">
                  <legend>主题</legend>
                  <div className="experience-options three">
                    {([
                      ["auto", "自动"],
                      ["light", "浅色"],
                      ["dark", "深色"],
                    ] as const).map(([value, label]) => (
                      <button
                        key={value}
                        type="button"
                        className={`experience-option ${themeMode === value ? "active" : ""}`}
                        aria-pressed={themeMode === value}
                        onClick={() => setThemeMode(value)}
                      >
                        <strong>{label}</strong>
                      </button>
                    ))}
                  </div>
                </fieldset>
                <fieldset className="experience-group">
                  <legend>配色</legend>
                  <div className="experience-options palettes">
                    {PALETTE_OPTIONS.map((option) => (
                      <button
                        key={option.value}
                        type="button"
                        className={`experience-option ${palette === option.value ? "active" : ""}`}
                        aria-pressed={palette === option.value}
                        onClick={() => setPalette(option.value)}
                      >
                        <strong>{option.label}</strong>
                      </button>
                    ))}
                  </div>
                </fieldset>
                <fieldset className="experience-group">
                  <legend>密度</legend>
                  <div className="experience-options">
                    <button
                      type="button"
                      className={`experience-option ${density === "comfortable" ? "active" : ""}`}
                      aria-pressed={density === "comfortable"}
                      onClick={() => setDensity("comfortable")}
                    >
                      <strong>舒适</strong>
                      <small>更多留白，适合阅读</small>
                    </button>
                    <button
                      type="button"
                      className={`experience-option ${density === "compact" ? "active" : ""}`}
                      aria-pressed={density === "compact"}
                      onClick={() => setDensity("compact")}
                    >
                      <strong>紧凑</strong>
                      <small>更高密度，适合浏览</small>
                    </button>
                  </div>
                </fieldset>
                <fieldset className="experience-group">
                  <legend>活跃度</legend>
                  <div className="experience-options">
                    <button
                      type="button"
                      className={`experience-option ${liveliness === "calm" ? "active" : ""}`}
                      aria-pressed={liveliness === "calm"}
                      onClick={() => setLiveliness("calm")}
                    >
                      <strong>安静</strong>
                      <small>平面、低噪音、专注</small>
                    </button>
                    <button
                      type="button"
                      className={`experience-option ${liveliness === "lively" ? "active" : ""}`}
                      aria-pressed={liveliness === "lively"}
                      onClick={() => setLiveliness("lively")}
                    >
                      <strong>活泼</strong>
                      <small>环境色、轻微浮起</small>
                    </button>
                  </div>
                </fieldset>
                <p className="experience-note">
                  活泼只增加氛围与轻微反馈，不改变布局和可读性。
                </p>
              </div>
            ) : null}
          </div>
          <details className="shortcut-settings" ref={shortcutRef}>
            <summary className="ghost">快捷键</summary>
            <div className="shortcut-panel">
              {(
                [
                  ["palette", "命令面板"],
                  ["newItem", "新建条目"],
                  ["search", "搜索"],
                  ["theme", "切换主题"],
                ] as const
              ).map(([key, label]) => (
                <label key={key}>
                  {label}
                  <input
                    value={shortcuts[key]}
                    onChange={(event) =>
                      setShortcuts((previous) => ({
                        ...previous,
                        [key]: event.target.value,
                      }))
                    }
                  />
                </label>
              ))}
              <button
                type="button"
                className="small"
                onClick={() => setShortcuts(DEFAULT_SHORTCUTS)}
              >
                恢复默认
              </button>
            </div>
          </details>
        </div>
      </header>

      {error ? (
        <div className="floating-error">
          <Banner tone="error" role="alert">
            {error}
          </Banner>
          <button
            type="button"
            className="floating-error-close"
            aria-label="关闭错误提示"
            onClick={() => setError(null)}
          >
            ×
          </button>
        </div>
      ) : null}

      <div className="workspace">
        <aside className="panel capture">
          <div className="capture-head">
            <div>
              <p className="eyebrow">{editing ? "Edit item" : "Capture"}</p>
              <h2>{editing ? "编辑条目" : "快速捕获"}</h2>
              <p className="capture-subtitle">
                {editing ? "修改后保存为新版本" : "先记下来，整理可以稍后"}
              </p>
            </div>
            <div className="capture-head-actions">
              <button
                type="button"
                className="small"
                onClick={() => setDetailedCaptureOpen(true)}
                aria-label="打开详细信息捕获"
              >
                详细捕获
              </button>
              <span className="capture-shortcut" title="保存快捷键">
                <kbd>⌘</kbd><kbd>↵</kbd>
              </span>
            </div>
          </div>
          {detailedCaptureOpen ? (
            <div className="capture-placeholder">
              <p className="hint">详细捕获窗口已打开。</p>
            </div>
          ) : (
            renderCaptureForm(Boolean(editing))
          )}


        </aside>

        <main className="panel main">
          <div className="main-head">
            <div>
              <h2>信息流</h2>
              <p className="status">{status}</p>
            </div>
            <SearchBar
              ref={searchInput}
              value={query}
              onChangeText={setQuery}
              onSubmit={() => void runSearch(query)}
              disabled={busy}
              placeholder={'搜索… 支持 AND/OR/NOT、title:、tag:、"短语"'}
            />
          </div>

          <nav className="view-tabs" aria-label="条目状态">
            {VIEWS.map((candidate) => {
              const count =
                candidate.id === "all"
                  ? allLifecycleCount
                  : lifecycleCounts.get(candidate.id);
              return (
                <UiButton
                  key={candidate.id}
                  className={view === candidate.id ? "active" : ""}
                  ariaPressed={view === candidate.id}
                  ariaLabel={count !== undefined ? `${candidate.label}，${count} 条` : candidate.label}
                  active={view === candidate.id}
                  onPress={() => changeView(candidate.id)}
                >
                  {candidate.label}
                  {count !== undefined ? (
                    <span className="view-tab-count">{count}</span>
                  ) : null}
                </UiButton>
              );
            })}
          </nav>

          <div className="view-toolbar" role="group" aria-label="视图工具">
            <div className="toolbar-group">
              <span className="toolbar-label">视图</span>
              <UiSelect
                value={activeViewId ?? "temp"}
                onChange={(value) => applyView(value === "temp" ? "" : value)}
                ariaLabel="保存视图"
                width={110}
                options={[
                  { value: "temp", label: "临时视图" },
                  ...views.map((saved) => ({ value: saved.id, label: saved.name })),
                ]}
              />
              <button
                type="button"
                className="small"
                aria-label="保存当前视图"
                onClick={() => void handleSaveView()}
                disabled={busy}
              >
                保存
              </button>
              <button
                type="button"
                className="small danger"
                aria-label="删除当前视图"
                onClick={() => void handleDeleteView()}
                disabled={busy || !activeViewId}
              >
                删除
              </button>
            </div>

            <div className="toolbar-group">
              <span className="toolbar-label">布局</span>
              <div className="layout-switch" role="group" aria-label="视图布局">
                {(["list", "table", "board"] as const).map((value) => (
                  <UiButton
                    key={value}
                    className={layout === value ? "active" : ""}
                    ariaPressed={layout === value}
                    active={layout === value}
                    onPress={() => {
                      setLayout(value);
                      if (value === "board" && view !== "all") changeView("all");
                    }}
                  >
                    {value === "list" ? "列表" : value === "table" ? "表格" : "看板"}
                  </UiButton>
                ))}
              </div>
            </div>

          </div>

          <div className="filter-toolbar" role="group" aria-label="筛选">
            <div className="toolbar-group">
              <span className="toolbar-label">标签</span>
              <UiSelect
                value={filterTag || "__all"}
                onChange={(value) => {
                  setFilterTag(value === "__all" ? "" : value);
                  setActiveViewId(null);
                }}
                ariaLabel="标签筛选"
                width={160}
                options={tagOptions}
              />
            </div>
            <div className="toolbar-group">
              <span className="toolbar-label">集合</span>
              <UiSelect
                value={filterCollection || "__all"}
                onChange={(value) => {
                  setFilterCollection(value === "__all" ? "" : value);
                  setActiveViewId(null);
                }}
                ariaLabel="集合筛选"
                width={160}
                options={collectionOptions}
              />
            </div>
            <div className="toolbar-group">
              <span className="toolbar-label">排序</span>
              <UiSelect
                value={sort}
                onChange={(value) => {
                  setSort(value);
                  setActiveViewId(null);
                }}
                ariaLabel="排序"
                width={100}
                options={[
                  { value: "updated", label: "更新时间" },
                  { value: "created", label: "创建时间" },
                  { value: "title", label: "标题" },
                  { value: "relevance", label: "相关度（搜索）" },
                ]}
              />
            </div>
            {hasActiveFilters ? (
              <div className="filter-summary" aria-label="当前筛选">
                {filterTag ? (
                  <button
                    type="button"
                    className="filter-chip"
                    onClick={() => {
                      setFilterTag("");
                      setActiveViewId(null);
                    }}
                    aria-label={`移除标签筛选 ${filterTag}`}
                  >
                    #{filterTag} <span aria-hidden="true">×</span>
                  </button>
                ) : null}
                {filterCollection ? (
                  <button
                    type="button"
                    className="filter-chip"
                    onClick={() => {
                      setFilterCollection("");
                      setActiveViewId(null);
                    }}
                    aria-label={`移除集合筛选 ${filterCollection}`}
                  >
                    {filterCollection} <span aria-hidden="true">×</span>
                  </button>
                ) : null}
                <button type="button" className="filter-clear" onClick={clearFilters}>
                  清除全部
                </button>
              </div>
            ) : null}
          </div>

          {layout === "board" ? (
            <div className="board-toolbar" role="group" aria-label="看板设置">
              <div className="toolbar-group">
                <span className="toolbar-label">分组</span>
                <UiSelect
                  ariaLabel="分组"
                  value={groupBy}
                  onChange={(value) => {
                    setGroupBy(value as BoardGroupBy);
                    setVisibleGroupColumns([]);
                  }}
                  width={80}
                  options={[
                    { value: "lifecycle", label: "状态" },
                    { value: "tag", label: "标签" },
                    { value: "collection", label: "集合" },
                  ]}
                />
              </div>
              <div className="toolbar-group">
                <span className="toolbar-label">列</span>
                {groupBy === "lifecycle"
                  ? (["active", "archived", "trashed"] as const).map((column) => (
                      <label key={column} className="column-option">
                        <UiCheckbox
                          checked={visibleColumns.includes(column)}
                          ariaLabel={`显示 ${column} 列`}
                          onCheckedChange={(checked) => {
                            setVisibleColumns((previous) => {
                              const next = checked
                                ? [...new Set([...previous, column])]
                                : previous.filter((value) => value !== column);
                              return next.length > 0 ? next : previous;
                            });
                          }}
                        />
                        {column === "active" ? "活跃" : column === "archived" ? "归档" : "回收站"}
                      </label>
                    ))
                  : boardGroupColumns.length > 0
                    ? boardGroupColumns.map((column) => (
                        <label key={column.id} className="column-option">
                          <UiCheckbox
                            checked={isGroupColumnVisible(column.id)}
                            ariaLabel={`显示 ${column.label} 列`}
                            onCheckedChange={(checked) =>
                              toggleGroupColumn(column.id, checked)
                            }
                          />
                          {column.label}
                        </label>
                      ))
                    : <span className="hint">暂无可分组列</span>}
              </div>
            </div>
          ) : null}

          <div className="list" aria-live="polite">
            {layout === "table" ? (
              <div className="table-wrap item-table">
                {displayItems.length === 0 ? (
                  <p className="table-empty">
                    {activeQuery ? "没有匹配结果" : emptyTitle(view)}
                  </p>
                ) : (
                  <table>
                    <thead>
                      <tr>
                        <th>标题</th>
                        <th>状态</th>
                        <th>版本</th>
                        <th>更新时间</th>
                        <th>标签 / 集合</th>
                        <th>操作</th>
                      </tr>
                    </thead>
                    <tbody>
                      {displayItems.map(({ item, highlights }) => (
                        <tr key={item.id}>
                          <td className="table-title">
                            {(() => {
                              const media = itemMedia(item);
                              return (
                                <>
                                  {media.images[0] ? (
                                    <img
                                      className="table-cover"
                                      src={thumbnailUrl(media.images[0].src)}
                                      alt=""
                                      loading="lazy"
                                    />
                                  ) : null}
                                  <span>
                                    {renderHighlighted(item.title, highlights, "title")}
                                  </span>
                                  {item.bookmark_source ? (
                                    <span
                                      className="source-badge"
                                      title={item.bookmark_source.folder_path.join(" / ")}
                                    >
                                      书签
                                    </span>
                                  ) : null}
                                  {media.attachments.length > 0 ? (
                                    <small className="table-media-hint">
                                      附件 {media.attachments.length}
                                    </small>
                                  ) : null}
                                </>
                              );
                            })()}
                          </td>
                          <td>
                            <Badge tone={item.lifecycle}>
                              {LIFECYCLE_LABELS[item.lifecycle]}
                            </Badge>
                          </td>
                          <td className="mono">v{item.version}</td>
                          <td className="mono">{formatDate(item.updated_at)}</td>
                          <td>
                            <span className="table-labels">
                              {[...item.tags.map((tag) => `#${tag}`), ...item.collections].join(
                                " · ",
                              ) || "—"}
                            </span>
                          </td>
                          <td>
                            <div className="table-actions">
                              <button
                                type="button"
                                className="small"
                                onClick={() => startEdit(item)}
                                disabled={busy || item.lifecycle !== "active"}
                              >
                                编辑
                              </button>
                              <button
                                type="button"
                                className="small"
                                onClick={() => void handleOpenHistory(item)}
                                disabled={busy}
                              >
                                历史
                              </button>
                            </div>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                )}
              </div>
            ) : layout === "board" ? (
              <BoardView
                items={displayItems.map(({ item }) => item)}
                busy={busy}
                groupBy={groupBy}
                visibleColumns={visibleColumns}
                visibleGroupColumns={visibleGroupColumns}
                onEdit={startEdit}
                onHistory={(item) => void handleOpenHistory(item)}
                onMove={(item, lifecycle) => {
                  const action =
                    lifecycle === "active"
                      ? "restore"
                      : lifecycle === "archived"
                        ? "archive"
                        : "trash";
                  if (action === "archive" && item.lifecycle !== "active") {
                    setStatus("只有活跃条目可以归档");
                    return;
                  }
                  void handleLifecycle(item, action);
                }}
              />
            ) : (
              <>
            {displayItems.length === 0 ? (
              <EmptyState
                title={activeQuery ? "没有匹配结果" : emptyTitle(view)}
                description={
                  activeQuery
                    ? "换个关键词，或切换状态筛选。"
                    : "从左侧写下第一条，或切换状态筛选。"
                }
              />
            ) : (
              displayItems.map(({ item, highlights }) => (
                <article className="item" key={item.id}>
                  <div className="item-head">
                    <h3>{renderHighlighted(item.title, highlights, "title")}</h3>
                    <div className="item-badges">
                      {item.bookmark_source ? (
                        <span
                          className="source-badge"
                          title={item.bookmark_source.folder_path.join(" / ")}
                        >
                          书签
                        </span>
                      ) : null}
                      <Badge tone={item.lifecycle}>
                        {LIFECYCLE_LABELS[item.lifecycle]}
                      </Badge>
                      <span className="mono">v{item.version}</span>
                    </div>
                  </div>
                  {(() => {
                    const media = itemMedia(item);
                    const hasMedia = media.images.length > 0 || media.attachments.length > 0;
                    const previewText = hasMedia ? itemPreviewText(item) : item.body;
                    if (!previewText) return null;
                    return (
                      <p className="item-body">
                        {!hasMedia && highlightFor(highlights, "body")
                          ? renderHighlighted(item.body, highlights, "body")
                          : previewText}
                      </p>
                    );
                  })()}
                  <ItemMedia item={item} onOpenImage={setPreviewImage} />
                  {item.tags.length > 0 ||
                  item.collections.length > 0 ||
                  item.relations.length > 0 ? (
                    <div className="meta-chips item-taxonomy">
                      {item.tags.map((tag) => (
                        <button
                          type="button"
                          className="chip tag"
                          key={`tag-${tag}`}
                          onClick={() => void runSearch(`tag:${tag}`)}
                          title={`搜索标签 ${tag}`}
                        >
                          #{tag}
                        </button>
                      ))}
                      {item.collections.map((collection) => (
                        <button
                          type="button"
                          className="chip collection"
                          key={`col-${collection}`}
                          onClick={() => void runSearch(`collection:${collection}`)}
                          title={`搜索集合 ${collection}`}
                        >
                          {collection}
                        </button>
                      ))}
                      {item.relations.map((relation) => (
                        <span
                          className="chip relation"
                          key={`${relation.predicate}-${relation.target_id}`}
                        >
                          {relation.predicate} → {itemLabel(relation.target_id)}
                        </span>
                      ))}
                    </div>
                  ) : null}
                  <div className="item-meta">
                    <span>{formatDate(item.updated_at)}</span>
                    <span className="mono">{item.id.slice(0, 12)}…</span>
                  </div>
                  <div className="item-actions">
                    {item.lifecycle === "active" ? (
                      <>
                        <button
                          type="button"
                          className="small"
                          onClick={() => startEdit(item)}
                          disabled={busy}
                        >
                          编辑
                        </button>
                        <button
                          type="button"
                          className="small"
                          onClick={() => void handleLifecycle(item, "archive")}
                          disabled={busy}
                        >
                          归档
                        </button>
                      </>
                    ) : null}
                    {item.lifecycle !== "trashed" ? (
                      <button
                        type="button"
                        className="small danger"
                        onClick={() => void handleLifecycle(item, "trash")}
                        disabled={busy}
                      >
                        删除
                      </button>
                    ) : null}
                    {item.lifecycle !== "active" ? (
                      <button
                        type="button"
                        className="small"
                        onClick={() => void handleLifecycle(item, "restore")}
                        disabled={busy}
                      >
                        恢复
                      </button>
                    ) : null}
                    <button
                      type="button"
                      className="small"
                      onClick={() => void handleOpenHistory(item)}
                      disabled={busy}
                    >
                      历史
                    </button>
                    <button
                      type="button"
                      className="small"
                      onClick={() => void handleLoadBacklinks(item.id)}
                      disabled={busy || backlinkBusy === item.id}
                    >
                      {backlinkBusy === item.id ? "…" : "反链"}
                    </button>
                  </div>
                  {backlinksByItem[item.id] ? (
                    <div className="backlinks">
                      {backlinksByItem[item.id].length === 0 ? (
                        <span className="hint">没有反链。</span>
                      ) : (
                        backlinksByItem[item.id].map((backlink) => (
                          <span
                            className="chip relation"
                            key={`${backlink.source_id}-${backlink.predicate}`}
                          >
                            {backlink.source_title} → {backlink.predicate}
                          </span>
                        ))
                      )}
                    </div>
                  ) : null}
                </article>
              ))
            )}
            {activeQuery && searchHasMore ? (
              <div className="load-more">
                <button
                  type="button"
                  onClick={() => void handleLoadMore()}
                  disabled={busy}
                >
                  {busy
                    ? "加载中…"
                    : `加载更多（${searchResults.length}/${searchTotal}）`}
                </button>
              </div>
            ) : null}
              </>
            )}
          </div>
        </main>

        <div className="activity-column">
          <section className="panel collection-panel" aria-label="集合">
          <h3>集合</h3>
          <form className="collection-create" onSubmit={handleCreateCollection}>
            <input
              value={newCollection}
              onChange={(event) => {
                setNewCollection(event.target.value);
                setCollectionError(null);
              }}
              placeholder="新集合名称"
              aria-label="新集合名称"
              aria-invalid={collectionError ? true : undefined}
              aria-describedby={collectionError ? "collection-error" : undefined}
            />
            <button type="submit" disabled={busy || !newCollection.trim()}>
              创建
            </button>
            {collectionError ? (
              <p id="collection-error" className="collection-error" role="alert">
                {collectionError}
              </p>
            ) : null}
          </form>
          <div className="collection-list">
            {collectionsList.length === 0 ? (
              <p className="hint">还没有集合。</p>
            ) : (
              collectionsList.map((collection) => {
                const count = collectionTotals[collection.name] ?? 0;
                return (
                  <div className="collection-row" key={collection.id}>
                    <span className="collection-label">
                      <span className="collection-name">{collection.name}</span>
                      <span className="collection-count" aria-label={`${count} 个条目`}>
                        {count}
                      </span>
                    </span>
                    <button
                      type="button"
                      className="small"
                      onClick={() => void handleRenameCollection(collection)}
                      disabled={busy}
                    >
                      改名
                    </button>
                    <button
                      type="button"
                      className="small danger"
                      onClick={() => void handleDeleteCollection(collection)}
                      disabled={busy}
                    >
                      删除
                    </button>
                  </div>
                );
              })
            )}
          </div>
          </section>
        {pluginCatalog.plugins.flatMap((plugin) =>
          plugin.views
            .filter((view) => view.location === "right-rail")
            .map((view) => (
              <button
                key={`${plugin.id}-${view.id}`}
                type="button"
                className="utility-trigger plugin-trigger"
                onClick={() => openPluginView(plugin, view)}
                title={view.description}
              >
                <span className="utility-trigger-icon" aria-hidden="true">◈</span>
                <span className="utility-trigger-copy">
                  <span className="eyebrow">Plugin</span>
                  <strong>{view.label}</strong>
                </span>
                <span className="utility-trigger-arrow" aria-hidden="true">→</span>
              </button>
            )),
        )}
        <button
          type="button"
          className="utility-trigger data-trigger"
          onClick={() => setMaintenanceOpen(true)}
        >
          <span className="utility-trigger-icon" aria-hidden="true">⌁</span>
          <span className="utility-trigger-copy">
            <span className="eyebrow">Data &amp; sync</span>
            <strong>数据主权、同步与维护</strong>
          </span>
          <span className="utility-trigger-arrow" aria-hidden="true">→</span>
        </button>
        <button
          type="button"
          className="utility-trigger activity-trigger"
          onClick={() => setActivityOpen(true)}
          title={`共 ${stats.events} 个事件，查看最近 ${events.length} 条`}
        >
          <span className="utility-trigger-icon" aria-hidden="true">◷</span>
          <span className="utility-trigger-copy">
            <span className="eyebrow">Activity &amp; audit</span>
            <strong>活动 / 审计</strong>
          </span>
          <span className="utility-trigger-count">{stats.events}</span>
        </button>
        </div>
      </div>

      {paletteOpen ? (
        <Suspense fallback={null}>
          <CommandPalette
            open={paletteOpen}
            onOpenChange={(open) => {
              if (!open) setPaletteOpen(false);
            }}
            query={paletteQuery}
            onQueryChange={setPaletteQuery}
            commands={paletteCommands}
          />
        </Suspense>
      ) : null}

      <ConfirmDialog
        open={confirmRequest !== null}
        title={confirmRequest?.title ?? ""}
        message={confirmRequest?.message ?? ""}
        confirmLabel={confirmRequest?.confirmLabel}
        cancelLabel={confirmRequest?.cancelLabel}
        busy={confirmBusy || busy}
        onConfirm={() => void handleConfirm()}
        onOpenChange={(open) => {
          if (!open && !confirmBusy) setConfirmRequest(null);
        }}
      />

      <PromptDialog
        open={promptRequest !== null}
        title={promptRequest?.title ?? ""}
        message={promptRequest?.message}
        label={promptRequest?.label}
        defaultValue={promptRequest?.defaultValue}
        placeholder={promptRequest?.placeholder}
        inputType={promptRequest?.inputType}
        confirmLabel={promptRequest?.confirmLabel}
        busy={promptBusy || busy}
        onConfirm={(value) => void handlePromptConfirm(value)}
        onOpenChange={(open) => {
          if (!open && !promptBusy) setPromptRequest(null);
        }}
      />

      {maintenanceOpen ? (
        <Modal
          open
          onOpenChange={(open) => {
            if (!open) setMaintenanceOpen(false);
          }}
          className="maintenance-dialog"
          ariaLabel="数据主权、同步与维护"
        >
          <div className="maintenance-head">
            <div>
              <p className="eyebrow">Data &amp; sync</p>
              <h3>数据主权、同步与维护</h3>
              <p>备份、恢复、同步和安全操作集中在这里，不打断快速捕获。</p>
            </div>
            <button
              type="button"
              className="maintenance-close"
              onClick={() => setMaintenanceOpen(false)}
            >
              关闭
            </button>
          </div>
          <div className="maintenance-grid">
            <section className="maintenance-card">
              <h3>导出与备份</h3>
              <div className="maintenance-actions">
                <button type="button" onClick={() => void handleExport()} disabled={busy}>
                  导出快照
                </button>
                <button type="button" onClick={() => void handleExportAssetBundle()} disabled={busy}>
                  导出资产包
                </button>
                <button type="button" onClick={() => void handleExportEncryptedBundle()} disabled={busy}>
                  导出加密包
                </button>
                <button type="button" onClick={() => void handleCreateBackup()} disabled={backupBusy}>
                  {backupBusy ? "备份中…" : "创建备份"}
                </button>
              </div>
              {backups.length > 0 ? (
                <div className="backup-list">
                  {backups.map((backup) => (
                    <div className="backup-row" key={backup.name}>
                      <span title={backup.name}>
                        {backup.created_at} · {formatBytes(backup.size)}
                      </span>
                      <button
                        type="button"
                        className="small"
                        onClick={() => void handleInspectBackup(backup.name)}
                        disabled={manifestBusy || backupBusy}
                      >
                        检查
                      </button>
                    </div>
                  ))}
                </div>
              ) : (
                <p className="hint">还没有备份。创建备份会写入 vault/backups。</p>
              )}
            </section>

            <section className="maintenance-card">
              <h3>恢复与导入</h3>
              <div className="maintenance-actions">
                <button type="button" onClick={() => fileInput.current?.click()} disabled={busy}>
                  导入快照
                </button>
                <button type="button" onClick={() => bundleInput.current?.click()} disabled={bundleImporting}>
                  {bundleImporting ? "导入中…" : "导入资产包"}
                </button>
                <button type="button" onClick={() => markdownInput.current?.click()} disabled={importingMarkdown}>
                  {importingMarkdown ? "导入中…" : "导入 Markdown"}
                </button>
              </div>
              <p className="hint">
                恢复只接受空 vault；导入会保留事件日志与哈希链。API 需要本地 session token。
              </p>
            </section>

            <section className="maintenance-card">
              <h3>同步</h3>
              {syncStatus ? (
                <p className="sync-meta">
                  设备 {syncStatus.device_id.slice(0, 8)} · head {syncStatus.head_seq} · 向量{" "}
                  {Object.keys(syncStatus.vector_clock).length} 设备
                </p>
              ) : null}
 

             <div className="maintenance-actions">
                <button type="button" onClick={() => void handleExportSyncPack()} disabled={syncBusy}>
                  导出同步包
                </button>
                <button type="button" onClick={() => syncPackInput.current?.click()} disabled={syncBusy}>
                  导入同步包
                </button>
                <button type="button" onClick={() => void handlePullSync()} disabled={syncBusy}>
                  {syncBusy ? "拉取中…" : "立即拉取"}
                </button>
                <button type="button" onClick={() => void handleFetchRss()} disabled={busy}>
                  RSS 导入
                </button>
              </div>
              <details className="peer-settings">
                <summary>Peer 同步</summary>
                <div className="peer-panel">
                  <input
                    value={peerUrl}
                    onChange={(event) => setPeerUrl(event.target.value)}
                    placeholder="http://127.0.0.1:8787"
                  />
                  <input
                    value={peerToken}
                    onChange={(event) => setPeerToken(event.target.value)}
                    placeholder="peer token"
                    type="password"
                  />
                  {syncPeers.length > 0 ? (
                    <select
                      value=""
                      onChange={(event) => {
                        const peer = syncPeers.find((value) => value.id === event.target.value);
                        setSelectedPeerId(event.target.value);
                        if (peer) {
                          setPeerUrl(peer.url);
                          setPeerToken(peer.token);
                        }
                      }}
                    >
                      <option value="">选择已保存 peer</option>
                      {syncPeers.map((peer) => (
                        <option key={peer.id} value={peer.id}>
                          {peer.name} · {peer.url}
                        </option>
                      ))}
                    </select>
                  ) : null}
                  <button type="button" className="small" onClick={() => void handleSavePeer()}>
                    保存当前 peer
                  </button>
                  {syncPeers.map((peer) => (
                    <span className="sync-meta" key={peer.id}>
                      {peer.name} · cursor {peer.since_seq} · ack {peer.remote_head}
                      {peer.last_error ? ` · ${peer.last_error}` : ""}
                      <button type="button" className="small" onClick={() => void handlePushPeer(peer.id)} disabled={syncBusy}>
                        推送
                      </button>
                      <button type="button" className="small danger" onClick={() => void handleDeletePeer(peer.id)}>
                        删除
                      </button>
                    </span>
                  ))}
                  <label>
                    <input type="checkbox" checked={autoSync} onChange={(event) => setAutoSync(event.target.checked)} />
                    每 60 秒自动拉取
                  </label>
                  <label>
                    <input type="checkbox" checked={autoPush} onChange={(event) => setAutoPush(event.target.checked)} />
                    每 60 秒自动推送
                  </label>
                </div>
              </details>
              <div className="maintenance-toggles">
                <label>
                  <input type="checkbox" checked={autoRefresh} onChange={(event) => setAutoRefresh(event.target.checked)} />
                  30s 刷新
                </label>
                <label>
                  <input type="checkbox" checked={liveRefresh} onChange={(event) => setLiveRefresh(event.target.checked)} />
                  SSE 实时
                </label>
              </div>
            </section>

            <section className="maintenance-card">
              <h3>安全与维护</h3>
              <div className="maintenance-actions">
                <button type="button" onClick={() => void handleRotateSessionKey()} disabled={busy}>
                  轮换会话密钥
                </button>
                <button type="button" onClick={() => void handleGcAssets()} disabled={gcBusy}>
                  {gcBusy ? "清理中…" : "清理未引用资产"}
                </button>
                <button type="button" onClick={() => void handleRebuildSearch()} disabled={rebuildBusy}>
                  {rebuildBusy ? "重建中…" : "重建搜索索引"}
                </button>
                {rebuildBusy ? (
                  <button type="button" className="danger" onClick={() => void handleCancelRebuild()}>
                    取消重建
                  </button>
                ) : null}
              </div>
              {diagnostics ? (
                <p className="hint">
                  {diagnostics.items} 条目 / {diagnostics.events} 事件 / {diagnostics.assets} 资产 / DB{" "}
                  {formatBytes(diagnostics.db_bytes)} / 索引 {formatBytes(diagnostics.index_bytes)} / Vault{" "}
                  {formatBytes(diagnostics.vault_bytes)}
                </p>
              ) : null}
            </section>
          </div>
          <input
            ref={syncPackInput}
            type="file"
            accept=".json,application/json"
            onChange={(event) => void handleImportSyncPack(event)}
            hidden
          />
          <input
            ref={bundleInput}
            type="file"
            accept=".tar,.tar.gz,.tgz,.age,application/x-tar,application/gzip,application/age"
            onChange={(event) => void handleImportAssetBundle(event)}
            hidden
          />
          <input
            ref={fileInput}
            type="file"
            accept="application/json,.json"
            hidden
            onChange={(event) => void handleImport(event)}
          />
          <input
            ref={markdownInput}
            type="file"
            accept=".md,.markdown,text/markdown,text/plain"
            multiple
            onChange={(event) => void handleImportMarkdown(event)}
            hidden
          />
        </Modal>
      ) : null}

      {activityOpen ? (
        <Modal
          open
          onOpenChange={(open) => {
            if (!open) setActivityOpen(false);
          }}
          className="activity-dialog"
          ariaLabel="活动与审计"
        >
          <div className="maintenance-head">
            <div>
              <p className="eyebrow">Activity &amp; audit</p>
              <h3>活动 / 审计</h3>
              <p>最近事件、审计链校验与锚点都在这里。</p>
            </div>
            <button
              type="button"
              className="maintenance-close"
              onClick={() => setActivityOpen(false)}
            >
              关闭
            </button>
          </div>
          <div className="activity-dialog-body">
            <div className="activity-dialog-toolbar">
              <div className="activity-dialog-count">
                <strong>{stats.events}</strong>
                <span>事件总数</span>
              </div>
              <div className="activity-dialog-actions">
                <button
                  type="button"
                  className="small"
                  onClick={() => void handleVerifyAudit()}
                  disabled={busy || auditBusy}
                >
                  {auditBusy ? "校验中…" : "校验链"}
                </button>
                <button
                  type="button"
                  className="small"
                  onClick={() => void handleCreateCheckpoint()}
                  disabled={busy || checkpointBusy}
                  title="创建并下载审计锚点"
                >
                  {checkpointBusy ? "锚定中…" : "锚定"}
                </button>
              </div>
            </div>

            <p className="activity-dialog-scope">
              下方显示最近 {events.length} 条
              {stats.events > events.length ? `（共 ${stats.events} 条）` : "（已显示全部）"}。
            </p>

            {auditReport ? (
              <div className={`audit-result ${auditReport.valid ? "ok" : "bad"}`}>
                <div className="audit-summary">
                  <strong>{auditReport.valid ? "链完整" : "链异常"}</strong>
                  <span>{auditReport.checked} 事件</span>
                </div>
                {auditReport.head_hash ? (
                  <div className="mono">
                    head {shortHash(auditReport.head_hash)}
                    {auditReport.head_seq !== null ? ` · #${auditReport.head_seq}` : ""}
                  </div>
                ) : null}
                {auditReport.errors.length > 0 ? (
                  <ul className="audit-errors">
                    {auditReport.errors.map((issue) => (
                      <li key={`${issue.seq}-${issue.kind}-${issue.event_id}`}>
                        #{issue.seq} {auditIssueLabel(issue.kind)}
                      </li>
                    ))}
                  </ul>
                ) : null}
                {auditReport.truncated ? (
                  <p className="hint">问题较多，仅展示前 50 个。</p>
                ) : null}
                <p className="hint">本机链完整不等于外部锚定；请对比 head hash。</p>
              </div>
            ) : (
              <p className="hint" style={{ margin: "0.8rem 0" }}>
                还没有校验结果。点击“校验链”确认本机事件链是否自洽。
              </p>
            )}

            <div className="activity-list-title">
              <h4>最近事件</h4>
              <span>
                {stats.events > events.length
                  ? `显示 ${events.length} / 共 ${stats.events}`
                  : `共 ${stats.events} 条`}
              </span>
            </div>
            {events.length === 0 ? (
              <div className="activity-empty">
                <strong>还没有事件</strong>
                <span>创建条目后，这里会显示不可变事件记录。</span>
              </div>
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
          </div>
        </Modal>
      ) : null}

      {syncReport ? (
        <Modal
          open
          onOpenChange={(open) => {
            if (!open) setSyncReport(null);
          }}
          className="manifest"
          ariaLabel="同步结果"
        >
            <p className="eyebrow">Sync report</p>
            <h3>同步结果</h3>
            <div className="manifest-grid">
              <div><span>应用 stream</span><strong>{syncReport.applied_streams}</strong></div>
              <div><span>应用事件</span><strong>{syncReport.applied_events}</strong></div>
              <div><span>冲突 stream</span><strong>{syncReport.conflicted_streams}</strong></div>
              <div><span>已解决</span><strong>{syncReport.resolved_conflicts}</strong></div>
              <div><span>跳过 stream</span><strong>{syncReport.skipped_streams}</strong></div>
              <div><span>跳过事件</span><strong>{syncReport.skipped_events}</strong></div>
            </div>
            {syncReport.conflicts.length > 0 ? (
              <p className="hint">
                冲突：
                {syncReport.conflicts.slice(0, 10).map((conflict) => (
                  <details key={conflict.stream_id} className="conflict-row">
                    <summary>
                      {conflict.title}（{conflict.fields.join(", ")}）
                    </summary>
                    <div className="conflict-values">
                      <div>
                        <strong>当前</strong>
                        <span>{conflict.current_title ?? "（缺失）"}</span>
                        <pre>{conflict.current_body ?? ""}</pre>
                      </div>
                      <div>
                        <strong>备份</strong>
                        <span>{conflict.backup_title}</span>
                        <pre>{conflict.backup_body}</pre>
                      </div>
                    </div>
                    <div className="conflict-choices">
                      {conflict.fields.map((field) => (
                        <span key={field} className="conflict-choice">
                          {field}
                          {(["ours", "theirs"] as const).map((side) => (
                            <button
                              key={side}
                              type="button"
                              className={`small ${
                                fieldChoices[conflict.stream_id]?.[field] === side
                                  ? "active"
                                  : ""
                              }`}
                              onClick={() =>
                                setFieldChoices((previous) => ({
                                  ...previous,
                                  [conflict.stream_id]: {
                                    ...(previous[conflict.stream_id] ?? {}),
                                    [field]: side,
                                  },
                                }))
                              }
                            >
                              {side === "ours" ? "当前" : "备份"}
                            </button>
                          ))}
                        </span>
                      ))}
                    </div>
                  </details>
                ))}
                {syncReport.conflicts.length > 10 ? " …" : ""}
                ；可改用 conflict_policy=theirs 或 field_lww 重新导入。
              </p>
            ) : (
              <p className="hint">同步完成，没有未解决冲突。</p>
            )}
            <div className="modal-actions">
              {lastSyncPack && syncReport.conflicts.length > 0 ? (
                <button
                  type="button"
                  className="primary"
                  onClick={() => void handleApplyFieldChoices()}
                  disabled={syncBusy}
                >
                  应用字段选择
                </button>
              ) : null}
              <button type="button" className="primary" onClick={() => setSyncReport(null)}>
                关闭
              </button>
            </div>
        </Modal>
      ) : null}

      {manifest ? (
        <Modal
          open
          onOpenChange={(open) => {
            if (!open) setManifest(null);
          }}
          className="manifest"
          ariaLabel="备份预览"
        >
            <p className="eyebrow">Restore manifest</p>
            <h3>备份预览</h3>
            <p className="mono manifest-name">{manifest.name}</p>
            <div className="manifest-grid">
              <div><span>创建</span><strong>{manifest.created_at}</strong></div>
              <div><span>快照</span><strong>v{manifest.schema_version}</strong></div>
              <div><span>条目</span><strong>{manifest.items}</strong></div>
              <div><span>事件</span><strong>{manifest.events}</strong></div>
              <div><span>资产</span><strong>{manifest.assets}</strong></div>
              <div><span>资产大小</span><strong>{formatBytes(manifest.asset_bytes)}</strong></div>
              <div><span>新增</span><strong>{manifest.new_items}</strong></div>
              <div><span>已存在</span><strong>{manifest.existing_items}</strong></div>
            </div>
            {manifest.removed_items > 0 ? (
              <div className="diff-details-list">
                <strong>覆盖会移除（{manifest.removed_items}）</strong>
                {manifest.removed.map((removed) => (
                  <details key={`removed-${removed.id}`}>
                    <summary>{removed.title}</summary>
                    <pre className="diff-view">{removed.body}</pre>
                  </details>
                ))}
              </div>
            ) : null}
            {manifest.changes.filter((change) => change.kind !== "same").length > 0 ? (
              <div className="manifest-list">
                <strong>内容变化</strong>
                {manifest.changes
                  .filter((change) => change.kind !== "same")
                  .slice(0, 20)
                  .map((change) => (
                    <span key={change.id}>
                      {change.title}
                      {change.kind === "new"
                        ? " · 新增"
                        : ` · ${change.changed_fields.join(", ")}`}
                    </span>
                  ))}
              </div>
            ) : null}
            {manifest.changes.filter((change) => change.body_changed).length > 0 ? (
              <div className="diff-details-list">
                <strong>正文 diff</strong>
                {manifest.changes
                  .filter((change) => change.body_changed)
                  .slice(0, 8)
                  .map((change) => (
                    <details key={`diff-${change.id}`}>
                      <summary>{change.title}</summary>
                      <pre className="diff-view">
                        {lineDiff(change.current_body ?? "", change.backup_body ?? "").map(
                          (line, index) => (
                            <span className={`diff-${line.kind}`} key={`${line.kind}-${index}`}>
                              {line.kind === "add" ? "+ " : line.kind === "remove" ? "- " : "  "}
                              {line.text}
                              {"\n"}
                            </span>
                          ),
                        )}
                      </pre>
                    </details>
                  ))}
              </div>
            ) : null}
            {manifest.changes.filter((change) => change.changed_fields.includes("blocks")).length > 0 ? (
              <div className="diff-details-list">
                <strong>Block diff</strong>
                {manifest.changes
                  .filter((change) => change.changed_fields.includes("blocks"))
                  .slice(0, 8)
                  .map((change) => (
                    <details key={`blocks-${change.id}`}>
                      <summary>{change.title}</summary>
                      <pre className="diff-view">
                        {lineDiff(change.current_blocks ?? "", change.backup_blocks ?? "").map(
                          (line, index) => (
                            <span className={`diff-${line.kind}`} key={`${line.kind}-${index}`}>
                              {line.kind === "add" ? "+ " : line.kind === "remove" ? "- " : "  "}
                              {line.text}
                              {"\n"}
                            </span>
                          ),
                        )}
                      </pre>
                    </details>
                  ))}
              </div>
            ) : null}
            {manifest.new_titles.length > 0 ? (
              <div className="manifest-list">
                <strong>将新增</strong>
                <span>{manifest.new_titles.join("、")}{manifest.new_items > manifest.new_titles.length ? " …" : ""}</span>
              </div>
            ) : null}
            {manifest.existing_titles.length > 0 ? (
              <div className="manifest-list">
                <strong>已存在（合并时跳过）</strong>
                <span>{manifest.existing_titles.join("、")}{manifest.existing_items > manifest.existing_titles.length ? " …" : ""}</span>
              </div>
            ) : null}
            <div className="modal-actions">
              <button type="button" className="small" onClick={() => setManifest(null)}>
                取消
              </button>
              <button
                type="button"
                className="small"
                onClick={() => {
                  if (manifest) {
                    void handleRestoreBackup(
                      manifest.name,
                      false,
                      false,
                      false,
                      manifest.plan_token,
                    );
                  }
                  setManifest(null);
                }}
                disabled={backupBusy}
              >
                恢复
              </button>
              <button
                type="button"
                className="small"
                onClick={() => {
                  if (manifest) {
                    void handleRestoreBackup(
                      manifest.name,
                      false,
                      true,
                      false,
                      manifest.plan_token,
                    );
                  }
                  setManifest(null);
                }}
                disabled={backupBusy}
              >
                合并
              </button>
              <button
                type="button"
                className="small"
                onClick={() => {
                  if (manifest) {
                    void handleRestoreBackup(
                      manifest.name,
                      false,
                      true,
                      true,
                      manifest.plan_token,
                    );
                  }
                  setManifest(null);
                }}
                disabled={backupBusy || manifest.existing_items === 0}
              >
                合并覆盖
              </button>
              <button
                type="button"
                className="primary"
                onClick={() => {
                  if (manifest) {
                    void handleRestoreBackup(
                      manifest.name,
                      true,
                      false,
                      false,
                      manifest.plan_token,
                    );
                  }
                  setManifest(null);
                }}
                disabled={backupBusy}
              >
                覆盖恢复
              </button>
            </div>
        </Modal>
      ) : null}

      {historyItem ? (
        <div className="modal-backdrop" onClick={() => setHistoryItem(null)}>
          <div className="modal history" onClick={(event) => event.stopPropagation()}>
            <h3>历史 · {historyItem.title}</h3>
            {historyBusy ? (
              <p className="hint">加载中…</p>
            ) : (
              <ol>
                {historyVersions
                  .slice()
                  .reverse()
                  .map((version) => (
                    <li key={version.version}>
                      <span className="mono">v{version.version}</span>
                      <span>{version.title}</span>
                      <time>{version.updated_at}</time>
                      <button
                        type="button"
                        className="small"
                        onClick={() => void handleRestoreVersion(version.version)}
                        disabled={
                          historyBusy ||
                          !historyItem ||
                          version.version === historyItem.version
                        }
                      >
                        恢复
                      </button>
                    </li>
                  ))}
              </ol>
            )}
            <div className="modal-actions">
              <button
                type="button"
                className="small"
                onClick={() => setHistoryItem(null)}
              >
                关闭
              </button>
              <button
                type="button"
                className="primary"
                onClick={() => void handleUndo()}
                disabled={historyBusy || historyVersions.length < 2}
              >
                撤销到上一版
              </button>
            </div>
          </div>
        </div>
      ) : null}

      {previewImage ? (
        <Modal
          open
          onOpenChange={(open) => {
            if (!open) setPreviewImage(null);
          }}
          className="media-lightbox"
          ariaLabel="查看图片"
        >
          <div className="media-lightbox-head">
            <div>
              <strong>{previewImage.alt}</strong>
              {previewImage.caption ? <p>{previewImage.caption}</p> : null}
            </div>
            <button type="button" className="small" onClick={() => setPreviewImage(null)}>
              关闭
            </button>
          </div>
          <img src={previewImage.src} alt={previewImage.alt} />
        </Modal>
      ) : null}

      {detailedCaptureOpen ? (
        <Modal
          open
          onOpenChange={(open) => {
            if (!open) setDetailedCaptureOpen(false);
          }}
          className="capture-dialog"
          ariaLabel="详细信息捕获"
        >
          <div className="capture-dialog-head">
            <div>
              <p className="eyebrow">Detailed capture</p>
              <h3>{editing ? "编辑条目" : "详细信息捕获"}</h3>
              <p>标题、正文、图片/附件、标签、集合与关系集中填写。</p>
            </div>
            <button
              type="button"
              className="small"
              onClick={() => setDetailedCaptureOpen(false)}
            >
              关闭
            </button>
          </div>
          <div className="capture-dialog-body">
            {renderCaptureForm(true)}
          </div>
        </Modal>
      ) : null}

      {pluginDialog ? (
        <Modal
          open
          onOpenChange={(open) => {
            if (!open) {
              setPluginDialog(null);
              setPluginReport(null);
              setPluginError(null);
              setPluginTab("report");
            }
          }}
          className="plugin-dialog"
          ariaLabel={`${pluginDialog.plugin.name} 插件`}
        >
          <div className="plugin-dialog-head">
            <div>
              <p className="eyebrow">Declarative plugin</p>
              <h3>{pluginDialog.plugin.name}</h3>
              <p>{pluginDialog.view.description}</p>
            </div>
            <button
              type="button"
              className="small"
              onClick={() => {
                setPluginDialog(null);
                setPluginReport(null);
                setPluginError(null);
                setPluginTab("report");
              }}
            >
              关闭
            </button>
          </div>
          <div className="plugin-dialog-body">
            <div className="plugin-capabilities">
              {pluginDialog.plugin.capabilities.map((capability) => (
                <span key={capability.id} className="plugin-chip" title={capability.description}>
                  {capability.label}
                </span>
              ))}
            </div>
            <div className="plugin-tabs" role="tablist" aria-label="Chrome 书签视图">
              <button
                type="button"
                role="tab"
                aria-selected={pluginTab === "report"}
                className={pluginTab === "report" ? "active" : ""}
                onClick={() => setPluginTab("report")}
              >
                扫描报告
              </button>
              <button
                type="button"
                role="tab"
                aria-selected={pluginTab === "library"}
                className={pluginTab === "library" ? "active" : ""}
                onClick={() => setPluginTab("library")}
              >
                书签暂存库
              </button>
            </div>
            {pluginTab === "report" ? (
              <>
                <p className="hint">
                  只读扫描：读取本机 Chrome 书签并生成报告，不写入条目、不联网、不修改 Chrome 文件。
                  macOS 若提示 Operation not permitted，请给运行 livehubd 的终端或应用授予“完全磁盘访问权限”后重启 daemon。
                </p>
                <button
                  type="button"
                  className="primary"
                  disabled={pluginBusy}
                  onClick={() => void runPluginScan()}
                >
                  {pluginBusy ? "扫描中…" : pluginDialog.view.action ? "扫描书签" : "运行"}
                </button>
                {pluginError ? (
                  <Banner tone="error" role="alert">
                    {pluginError}
                  </Banner>
                ) : null}
                {pluginReport ? <ChromeBookmarkReport report={pluginReport} /> : null}
              </>
            ) : (
              <BookmarkLibrary
                onPromoted={() => {
                  void refresh();
                }}
              />
            )}
          </div>
        </Modal>
      ) : null}

      <footer className="footer">
        <span>LiveHub · P1.95</span>
        <span>SQLite journal + projection · Tantivy search · React</span>
      </footer>
      </div>
      <ToastHost />
    </TamaguiProvider>
  );
}

function formatBytes(value: number): string {
  if (value < 1024) return `${value} B`;
  if (value < 1024 * 1024) return `${(value / 1024).toFixed(1)} KB`;
  return `${(value / (1024 * 1024)).toFixed(1)} MB`;
}

function splitLabels(value: string): string[] {
  const seen = new Set<string>();
  const labels: string[] = [];
  for (const part of value.split(/[,，]/)) {
    const label = part.trim();
    if (label && !seen.has(label)) {
      seen.add(label);
      labels.push(label);
    }
  }
  return labels;
}

function downloadJson(filename: string, value: unknown) {
  const blob = new Blob([JSON.stringify(value, null, 2)], {
    type: "application/json",
  });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  document.body.append(anchor);
  anchor.click();
  anchor.remove();
  URL.revokeObjectURL(url);
}

function highlightFor(
  highlights: SearchHighlight[],
  field: "title" | "body",
): SearchHighlight | undefined {
  return highlights.find((highlight) => highlight.field === field);
}

function renderHighlighted(
  text: string,
  highlights: SearchHighlight[],
  field: "title" | "body",
): ReactNode {
  const highlight = highlightFor(highlights, field);
  if (!highlight) {
    return text;
  }

  const chars = Array.from(highlight.snippet);
  const ranges = [...highlight.ranges].sort((left, right) => left.start - right.start);
  const nodes: ReactNode[] = [];
  let cursor = 0;

  ranges.forEach((range, index) => {
    const start = Math.max(cursor, Math.min(range.start, chars.length));
    const end = Math.max(start, Math.min(range.end, chars.length));
    if (start > cursor) {
      nodes.push(chars.slice(cursor, start).join(""));
    }
    if (end > start) {
      nodes.push(
        <mark key={`${start}-${end}-${index}`}>
          {chars.slice(start, end).join("")}
        </mark>,
      );
    }
    cursor = Math.max(cursor, end);
  });

  if (cursor < chars.length) {
    nodes.push(chars.slice(cursor).join(""));
  }
  return nodes.length > 0 ? nodes : highlight.snippet;
}

function auditIssueLabel(kind: "prev_hash_mismatch" | "hash_mismatch"): string {
  return kind === "prev_hash_mismatch" ? "前序哈希不匹配" : "事件哈希不匹配";
}

function emptyTitle(view: View): string {
  if (view === "archived") {
    return "没有已归档条目";
  }
  if (view === "trashed") {
    return "回收站是空的";
  }
  if (view === "all") {
    return "还没有条目";
  }
  return "还没有活跃条目";
}

function asMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}
