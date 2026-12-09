export type Item = {
  id: string;
  title: string;
  body: string;
  created_at: string;
  updated_at: string;
  version: number;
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

type RpcPayload<T> = {
  result?: T;
  error?: {
    code?: number;
    message?: string;
  };
};

async function rpc<T>(method: string, params?: unknown): Promise<T> {
  const response = await fetch("/rpc", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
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

export function listItems(limit = 100): Promise<Item[]> {
  return rpc<Item[]>("items.list", { limit });
}

export function searchItems(query: string, limit = 100): Promise<Item[]> {
  return rpc<Item[]>("items.search", { query, limit });
}

export function createItem(title: string, body: string): Promise<Item> {
  return rpc<Item>("items.create", { title, body });
}

export function recentEvents(limit = 50): Promise<AuditEvent[]> {
  return rpc<AuditEvent[]>("events.list", { limit });
}

export function getStats(): Promise<Stats> {
  return rpc<Stats>("data.stats");
}

export async function importSnapshot(file: File): Promise<{
  items: number;
  events: number;
}> {
  const text = await file.text();
  JSON.parse(text);

  const response = await fetch("/api/import", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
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
