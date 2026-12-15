export type Lifecycle = "active" | "archived" | "trashed";

export type ItemVersion = {
  version: number;
  title: string;
  body: string;
  updated_at: string;
};

export type ItemRelation = {
  predicate: string;
  target_id: string;
};

export type InlineMark = {
  start: number;
  end: number;
  kind: "bold" | "italic" | "code" | "link";
  href?: string;
};

export type StructuredBlock = {
  id: string;
  kind:
    | "paragraph"
    | "heading1"
    | "heading2"
    | "quote"
    | "bullet"
    | "code"
    | "table"
    | "image"
    | "attachment"
    | "callout";
  text: string;
  marks: InlineMark[];
  data: { type: "none" } | Record<string, unknown>;
  children: StructuredBlock[];
};

export type BlockDocument = {
  schema_version: number;
  blocks: StructuredBlock[];
};

export type Item = {
  id: string;
  title: string;
  body: string;
  created_at: string;
  updated_at: string;
  version: number;
  lifecycle: Lifecycle;
  tags: string[];
  collections: string[];
  relations: ItemRelation[];
  blocks: BlockDocument;
  collection_ids?: string[];
  bookmark_source?: {
    bookmark_id: string;
    source_id: string;
    url: string;
    folder_path: string[];
    root: string;
  };
};

export type AuditEvent = {
  seq: number;
  event_id: string;
  event_type: string;
  item_id: string | null;
  recorded_at: string;
  hash: string;
};

export type Stats = {
  items: number;
  events: number;
};

export type TextRange = {
  start: number;
  end: number;
};

export type SearchHighlight = {
  field: string;
  snippet: string;
  ranges: TextRange[];
};

export type SearchPageItem = {
  item: Item;
  score: number;
  highlights: SearchHighlight[];
};

export type FacetCount = { value: string; count: number };

export type Facets = {
  lifecycle: FacetCount[];
  tags: FacetCount[];
  collections: FacetCount[];
};

export type SearchPage = {
  items: SearchPageItem[];
  total: number;
  offset: number;
  limit: number;
  has_more: boolean;
  next_cursor: string | null;
};

export type AuditIssueKind = "prev_hash_mismatch" | "hash_mismatch";

export type AuditIssue = {
  seq: number;
  event_id: string;
  kind: AuditIssueKind;
  expected: string;
  actual: string;
};

export type AuditVerification = {
  checked: number;
  valid: boolean;
  head_seq: number | null;
  head_hash: string | null;
  errors: AuditIssue[];
  truncated: boolean;
};

export type Backup = {
  name: string;
  created_at: string;
  size: number;
};

export type Diagnostics = {
  items: number;
  events: number;
  assets: number;
  asset_bytes: number;
  backups: number;
  db_bytes: number;
  vault_bytes: number;
  index_bytes: number;
};

export type Asset = {
  id: string;
  name: string;
  mime: string;
  size: number;
  created_at: string;
  url: string;
  thumbnail_url: string;
};

export type SavedView = {
  id: string;
  name: string;
  query: string;
  lifecycle: Lifecycle | null;
  tag: string | null;
  collection: string | null;
  sort: string;
  layout: string | null;
  columns: string | null;
  created_at: string;
  updated_at: string;
};

export type Collection = {
  id: string;
  name: string;
  created_at: string;
  updated_at: string;
};

export type Backlink = {
  source_id: string;
  source_title: string;
  predicate: string;
  target_id: string;
};

export type AuditCheckpoint = {
  schema_version: number;
  checkpoint_id: string;
  created_at: string;
  head_seq: number;
  head_hash: string;
  event_count: number;
  note: string | null;
  checkpoint_hash: string;
};

type RpcPayload<T> = {
  result?: T;
  error?: {
    code?: number;
    message?: string;
  };
};

let sessionRequest: Promise<void> | null = null;

export function ensureSession(): Promise<void> {
  sessionRequest ??= fetch("/api/session", {
    headers: { "X-LiveHub-Request": "1" },
    credentials: "same-origin",
  }).then((response) => {
    if (!response.ok) {
      throw new Error(`session failed (HTTP ${response.status})`);
    }
  });
  return sessionRequest;
}

async function rpc<T>(method: string, params?: unknown): Promise<T> {
  await ensureSession();

  const response = await fetch("/rpc", {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "X-LiveHub-Request": "1",
    },
    credentials: "same-origin",
    body: JSON.stringify({
      jsonrpc: "2.0",
      id: crypto.randomUUID(),
      method,
      params,
    }),
  });

  if (!response.ok) {
    throw new Error(`HTTP ${response.status}: ${response.statusText}`);
  }

  const payload = (await response.json()) as RpcPayload<T>;
  if (payload.error) {
    throw new Error(payload.error.message ?? "LiveHub request failed");
  }
  if (payload.result === undefined) {
    throw new Error("LiveHub returned an empty result");
  }
  return payload.result;
}

export function listItems(options: {
  lifecycle?: Lifecycle | "all";
  tag?: string;
  collection?: string;
  collectionId?: string;
  sort?: string;
  limit?: number;
}): Promise<Item[]> {
  return rpc<Item[]>("items.list", {
    lifecycle: options.lifecycle,
    tag: options.tag,
    collection: options.collection,
    collection_id: options.collectionId,
    sort: options.sort,
    limit: options.limit ?? 100,
  });
}

export type RebuildStatus = {
  running: boolean;
  total: number;
  done: number;
  progress: number;
  error: string | null;
};

export function startRebuildSearch(): Promise<RebuildStatus> {
  return rpc<RebuildStatus>("search.rebuild_async", {});
}

export function getRebuildStatus(): Promise<RebuildStatus> {
  return rpc<RebuildStatus>("search.rebuild_status", {});
}

export function cancelRebuildSearch(): Promise<RebuildStatus> {
  return rpc<RebuildStatus>("search.rebuild_cancel", {});
}

export function rebuildSearch(): Promise<{ items: number; duration_ms: number }> {
  return rpc<{ items: number; duration_ms: number }>("search.rebuild", {});
}

export function fetchRss(url: string): Promise<{ entries: { title: string; body: string }[] }> {
  return rpc<{ entries: { title: string; body: string }[] }>("connectors.rss", { url });
}

export function getFacets(lifecycle?: Lifecycle | "all"): Promise<Facets> {
  return rpc<Facets>("items.facets", { lifecycle });
}

export function searchItems(
  query: string,
  lifecycle: Lifecycle | "all" = "active",
  limit = 100,
): Promise<Item[]> {
  return rpc<Item[]>("items.search", { query, lifecycle, limit });
}

export function searchPage(
  query: string,
  lifecycle: Lifecycle | "all" = "active",
  cursor: string | null = null,
  limit = 20,
  sort = "relevance",
): Promise<SearchPage> {
  return rpc<SearchPage>("items.search_page", {
    query,
    lifecycle,
    cursor,
    limit,
    sort,
  });
}

export function createItem(
  title: string,
  body: string,
  blocks?: BlockDocument,
): Promise<Item> {
  return rpc<Item>("items.create", { title, body, blocks });
}

export function updateItem(
  id: string,
  title: string,
  body: string,
  tags: string[],
  collections: string[],
  relations: ItemRelation[],
  blocks: BlockDocument,
  expectedVersion: number,
): Promise<Item> {
  return rpc<Item>("items.update", {
    id,
    title,
    body,
    tags,
    collections,
    relations,
    blocks,
    expected_version: expectedVersion,
  });
}

export function bulkImportItems(
  items: { title: string; body: string }[],
): Promise<{ imported: number }> {
  return rpc<{ imported: number }>("items.import_bulk", { items });
}

export function itemHistory(id: string): Promise<ItemVersion[]> {
  return rpc<ItemVersion[]>("items.history", { id });
}

export function undoItem(id: string): Promise<Item> {
  return rpc<Item>("items.undo", { id });
}

export function restoreItemVersion(id: string, version: number): Promise<Item> {
  return rpc<Item>("items.restore_version", { id, version });
}

export function archiveItem(id: string, expectedVersion: number): Promise<Item> {
  return rpc<Item>("items.archive", { id, expected_version: expectedVersion });
}

export function trashItem(id: string, expectedVersion: number): Promise<Item> {
  return rpc<Item>("items.trash", { id, expected_version: expectedVersion });
}

export function restoreItem(id: string, expectedVersion: number): Promise<Item> {
  return rpc<Item>("items.restore", { id, expected_version: expectedVersion });
}

export function recentEvents(limit = 50): Promise<AuditEvent[]> {
  return rpc<AuditEvent[]>("events.list", { limit });
}

export function getStats(): Promise<Stats> {
  return rpc<Stats>("data.stats");
}

export function verifyAudit(): Promise<AuditVerification> {
  return rpc<AuditVerification>("audit.verify", {});
}

export function createCheckpoint(note?: string): Promise<AuditCheckpoint> {
  return rpc<AuditCheckpoint>("audit.checkpoint", { note });
}

export function listCollections(): Promise<Collection[]> {
  return rpc<Collection[]>("collections.list", {});
}

export function listViews(): Promise<SavedView[]> {
  return rpc<SavedView[]>("views.list", {});
}

export function createView(input: {
  name: string;
  query: string;
  lifecycle?: Lifecycle;
  tag?: string;
  collection?: string;
  sort: string;
  layout?: string;
  columns?: string;
}): Promise<SavedView> {
  return rpc<SavedView>("views.create", input);
}

export function deleteView(id: string): Promise<{ deleted: boolean }> {
  return rpc<{ deleted: boolean }>("views.delete", { id });
}

export function createCollection(name: string): Promise<Collection> {
  return rpc<Collection>("collections.create", { name });
}

export function renameCollection(id: string, name: string): Promise<Collection> {
  return rpc<Collection>("collections.rename", { id, name });
}

export function deleteCollection(id: string): Promise<{ deleted: boolean }> {
  return rpc<{ deleted: boolean }>("collections.delete", { id });
}

export function listBacklinks(itemId: string): Promise<Backlink[]> {
  return rpc<Backlink[]>("relations.backlinks", { item_id: itemId });
}

export type RestoreChange = {
  id: string;
  title: string;
  current_title: string | null;
  kind: "new" | "same" | "changed";
  title_changed: boolean;
  body_changed: boolean;
  changed_fields: string[];
  current_body: string | null;
  backup_body: string | null;
  current_blocks: string | null;
  backup_blocks: string | null;
};

export type RestoreManifest = {
  name: string;
  created_at: string;
  schema_version: number;
  items: number;
  events: number;
  assets: number;
  asset_bytes: number;
  new_items: number;
  existing_items: number;
  new_titles: string[];
  existing_titles: string[];
  changes: RestoreChange[];
  removed_items: number;
  removed_titles: string[];
  removed: { id: string; title: string; body: string }[];
  plan_token: string;
};

export function inspectBackup(name: string): Promise<RestoreManifest> {
  return rpc<RestoreManifest>("backups.inspect", { name });
}

export async function importAssetBundle(
  file: File,
  passphrase?: string,
): Promise<{ imported: number }> {
  await ensureSession();
  const compressed = /\.(gz|tgz)$/i.test(file.name);
  const encrypted = Boolean(passphrase);
  const response = await fetch("/api/assets/bundle", {
    method: "POST",
    headers: {
      "content-type": encrypted
        ? "application/age"
        : compressed
          ? "application/gzip"
          : "application/x-tar",
      "X-LiveHub-Request": "1",
      ...(passphrase ? { "X-LiveHub-Passphrase": passphrase } : {}),
    },
    body: file,
  });
  if (!response.ok) {
    throw new Error(`bundle import failed: ${response.status} ${response.statusText}`);
  }
  return (await response.json()) as { imported: number };
}

export async function exportEncryptedBundle(passphrase: string): Promise<Blob> {
  await ensureSession();
  const response = await fetch("/api/assets/bundle?encrypt=1", {
    headers: { "X-LiveHub-Passphrase": passphrase, "X-LiveHub-Request": "1" },
  });
  if (!response.ok) {
    throw new Error(`encrypted bundle export failed: ${response.status}`);
  }
  return response.blob();
}

export type SyncStatus = {
  device_id: string;
  items: number;
  events: number;
  head_seq: number;
  head_hash: string;
  vector_clock: Record<string, number>;
};

export type SyncPack = {
  device_id: string;
  from_seq: number;
  to_seq: number;
  items: Item[];
  events: unknown[];
  vector_clock: Record<string, number>;
};

export type SyncApplyReport = {
  applied_streams: number;
  applied_events: number;
  skipped_streams: number;
  conflicted_streams: number;
  resolved_conflicts: number;
  skipped_events: number;
  conflicts: {
    stream_id: string;
    title: string;
    fields: string[];
    current_title: string | null;
    backup_title: string;
    current_body: string | null;
    backup_body: string;
  }[];
};

export function getSyncStatus(): Promise<SyncStatus> {
  return rpc<SyncStatus>("sync.status", {});
}

export function exportSyncPack(since = 0): Promise<SyncPack> {
  return rpc<SyncPack>("sync.pack", { since });
}

export function applySyncPack(
  pack: SyncPack,
  conflictPolicy: "skip" | "theirs" | "fields" | "lww" | "field_lww" = "fields",
  fieldChoices: { stream_id: string; field: string; side: "ours" | "theirs" }[] = [],
): Promise<SyncApplyReport> {
  return rpc<SyncApplyReport>("sync.apply_pack", {
    pack,
    conflict_policy: conflictPolicy,
    field_choices: fieldChoices,
  });
}

export type SyncPeer = {
  id: string;
  name: string;
  url: string;
  token: string;
  since_seq: number;
  remote_head: number;
  enabled: boolean;
  last_synced_at: string | null;
  last_error: string | null;
  created_at: string;
  updated_at: string;
};

export function listSyncPeers(): Promise<SyncPeer[]> {
  return rpc<SyncPeer[]>("sync.peers.list", {});
}

export function saveSyncPeer(input: {
  id?: string;
  name: string;
  url: string;
  token: string;
  since_seq?: number;
  remote_head?: number;
  enabled?: boolean;
}): Promise<SyncPeer> {
  return rpc<SyncPeer>("sync.peers.save", input);
}

export function deleteSyncPeer(id: string): Promise<{ deleted: boolean }> {
  return rpc<{ deleted: boolean }>("sync.peers.delete", { id });
}

export function pushSyncPeer(id: string): Promise<SyncApplyReport> {
  return rpc<SyncApplyReport>("sync.push_peer", { id });
}

export function pullSync(
  peerUrl: string,
  token: string,
  since = 0,
  conflictPolicy: "skip" | "theirs" | "fields" | "lww" | "field_lww" = "fields",
  peerId?: string,
): Promise<SyncApplyReport> {
  return rpc<SyncApplyReport>("sync.pull", {
    peer_url: peerUrl,
    token,
    since,
    conflict_policy: conflictPolicy,
    peer_id: peerId,
  });
}

export function rotateSessionKey(): Promise<{ rotated: boolean }> {
  return rpc("auth.rotate");
}

export function createBackup(keep = 10): Promise<Backup> {
  return rpc<Backup>("backups.create", { keep });
}

export function listBackups(): Promise<Backup[]> {
  return rpc<Backup[]>("backups.list", {});
}

export function restoreBackup(
  name: string,
  replace = false,
  merge = false,
  overwriteConflicts = false,
  planToken?: string,
): Promise<{
  items: number;
  events: number;
  added: number;
  updated: number;
  skipped: number;
  pre_backup: string | null;
  replaced: boolean;
  merged: boolean;
}> {
  return rpc("backups.restore", {
    name,
    replace,
    merge,
    overwrite_conflicts: overwriteConflicts,
    plan_token: planToken,
  });
}

export function getDiagnostics(): Promise<Diagnostics> {
  return rpc<Diagnostics>("diagnostics.get", {});
}

export function gcAssets(): Promise<{ removed: number }> {
  return rpc<{ removed: number }>("assets.gc", {});
}

export async function uploadAsset(file: File): Promise<Asset> {
  const data = await new Promise<string>((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      const result = typeof reader.result === "string" ? reader.result : "";
      resolve(result.split(",", 2)[1] ?? "");
    };
    reader.onerror = () => reject(reader.error ?? new Error("read failed"));
    reader.readAsDataURL(file);
  });
  return rpc<Asset>("assets.upload", {
    name: file.name,
    mime: file.type || "application/octet-stream",
    data,
  });
}

export async function importSnapshot(file: File): Promise<{
  items: number;
  events: number;
}> {
  await ensureSession();

  const text = await file.text();
  JSON.parse(text);

  const response = await fetch("/api/import", {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "X-LiveHub-Request": "1",
    },
    credentials: "same-origin",
    body: text,
  });

  if (!response.ok) {
    const payload = (await response.json().catch(() => null)) as {
      error?: string;
    } | null;
    throw new Error(payload?.error ?? `Import failed (HTTP ${response.status})`);
  }

  return (await response.json()) as { items: number; events: number };
}



export type PluginCapability = {
  id: string;
  label: string;
  description: string;
};

export type PluginAction = {
  id: string;
  label: string;
  capability: string;
  handler: string;
};

export type PluginView = {
  id: string;
  label: string;
  location: string;
  action?: string;
  description: string;
};

export type PluginManifest = {
  schema_version: number;
  id: string;
  name: string;
  version: string;
  description: string;
  capabilities: PluginCapability[];
  actions: PluginAction[];
  views: PluginView[];
};

export type PluginCatalog = {
  plugins: PluginManifest[];
  errors: { plugin: string; error: string }[];
};

export type ChromeBookmarkDuplicateGroup = {
  url: string;
  count: number;
  profiles: string[];
};

export type ChromeBookmarkFolderReport = {
  root: string;
  path: string[];
  count: number;
};

export type ChromeBookmarkProfileInventory = {
  profile: string;
  display_name: string | null;
  status: string;
  bookmarks_file: boolean;
  bookmarks: number;
  included: boolean;
  warnings: string[];
};

export type ChromeBookmarkProfileReport = {
  profile: string;
  display_name: string | null;
  source: string;
  bookmarks: number;
  folders: number;
  roots: Record<string, number>;
  folder_list: ChromeBookmarkFolderReport[];
  protocols: Record<string, number>;
  duplicate_url_groups: number;
  flagged_protocols: string[];
  date_added_min: string | null;
  date_added_max: string | null;
  warnings: string[];
};

export type ChromeBookmarkScanReport = {
  root: string;
  scanned_at: string;
  profiles: ChromeBookmarkProfileReport[];
  profile_inventory: ChromeBookmarkProfileInventory[];
  total_bookmarks: number;
  total_folders: number;
  unique_urls: number;
  duplicate_url_groups: number;
  duplicate_occurrences: number;
  duplicate_groups: ChromeBookmarkDuplicateGroup[];
  protocols: Record<string, number>;
  flagged_protocols: string[];
  date_added_min: string | null;
  date_added_max: string | null;
  warnings: string[];
};

export async function listPlugins(): Promise<PluginCatalog> {
  const result = await rpc<PluginCatalog | null>("plugins.list", {});
  return {
    plugins: Array.isArray(result?.plugins) ? result.plugins : [],
    errors: Array.isArray(result?.errors) ? result.errors : [],
  };
}

export function runPluginAction<T>(
  pluginId: string,
  action: string,
  params: Record<string, unknown> = {},
): Promise<{ plugin_id: string; action: string; result: T }> {
  return rpc("plugins.run", {
    plugin_id: pluginId,
    action,
    params,
  });
}



export type StagedBookmark = {
  id: string;
  source_id: string;
  external_id: string;
  root: string;
  folder_path: string[];
  title: string;
  url_raw: string;
  url_key: string;
  domain: string;
  date_added: string | null;
  date_last_used: string | null;
  status: string;
  target_tags: string[];
  target_collections: string[];
  item_id: string | null;
  imported_at: string;
  updated_at: string;
};

export type BookmarkFacet = {
  value: string;
  label: string;
  count: number;
};

export type BookmarkFacets = {
  profiles: BookmarkFacet[];
  folders: BookmarkFacet[];
  domains: BookmarkFacet[];
  statuses: BookmarkFacet[];
  duplicate_groups: number;
};

export type BookmarkList = {
  bookmarks: StagedBookmark[];
  total: number;
};

export type BookmarkListParams = {
  source_id?: string;
  folder_path?: string[];
  domain?: string;
  status?: string;
  duplicate_only?: boolean;
  query?: string;
  limit?: number;
  offset?: number;
};

export function listStagedBookmarks(params: BookmarkListParams = {}): Promise<BookmarkList> {
  return rpc<BookmarkList>("bookmarks.list", params);
}

export function getBookmarkFacets(): Promise<BookmarkFacets> {
  return rpc<BookmarkFacets>("bookmarks.facets", {});
}

export function updateStagedBookmarks(
  ids: string[],
  patch: {
    status?: string;
    tags?: string[];
    collections?: string[];
  },
): Promise<{ updated: number }> {
  return rpc<{ updated: number }>("bookmarks.update", { ids, ...patch });
}

export function promoteBookmarks(ids: string[]): Promise<{
  promoted: { bookmark_id: string; item_id: string; title: string }[];
  skipped: { id: string; reason: string }[];
}> {
  return rpc("bookmarks.promote", { ids });
}

export function formatDate(value: string): string {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return value;
  }
  return date.toLocaleString();
}

export function shortHash(value: string): string {
  return value.length > 14 ? `${value.slice(0, 10)}…` : value;
}
