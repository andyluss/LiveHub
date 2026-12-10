import { expect, test } from "@playwright/test";

type MockItem = {
  id: string;
  title: string;
  body: string;
  created_at: string;
  updated_at: string;
  version: number;
  lifecycle: "active" | "archived" | "trashed";
  tags: string[];
  collections: string[];
  relations: never[];
  blocks: { schema_version: number; blocks: never[] };
};

function item(id: string, title: string, lifecycle: MockItem["lifecycle"]): MockItem {
  return {
    id,
    title,
    body: "playwright body",
    created_at: "2026-12-10T00:00:00Z",
    updated_at: "2026-12-10T00:00:00Z",
    version: 1,
    lifecycle,
    tags: [],
    collections: [],
    relations: [],
    blocks: { schema_version: 1, blocks: [] },
  };
}

test("drag an active card into the archived column", async ({ page }) => {
  let items = [item("e2e-1", "E2E active", "active")];

  await page.route("**/api/session", (route) =>
    route.fulfill({ status: 200, body: "" }),
  );

  await page.route("**/rpc", async (route) => {
    const request = route.request().postDataJSON() as {
      id: string;
      method: string;
      params?: { id?: string };
    };
    let result: unknown = null;
    switch (request.method) {
      case "items.list":
        result = items;
        break;
      case "events.list":
        result = [];
        break;
      case "data.stats":
        result = { items: items.length, events: 0 };
        break;
      case "collections.list":
      case "views.list":
      case "backups.list":
        result = [];
        break;
      case "diagnostics.get":
        result = {
          items: items.length,
          events: 0,
          assets: 0,
          asset_bytes: 0,
          backups: 0,
          db_bytes: 0,
        };
        break;
      case "items.archive": {
        const id = request.params?.id;
        items = items.map((entry) =>
          entry.id === id ? { ...entry, lifecycle: "archived", version: 2 } : entry,
        );
        result = items.find((entry) => entry.id === id);
        break;
      }
      default:
        result = null;
    }
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ jsonrpc: "2.0", id: request.id, result }),
    });
  });

  await page.goto("/");
  await page.getByRole("button", { name: "看板" }).click();

  const card = page.getByText("E2E active").locator("..");
  await expect(card).toBeVisible();
  const archivedColumn = page
    .getByRole("heading", { name: "已归档" })
    .locator("..")
    .locator("..");
  await card.dragTo(archivedColumn);

  await expect(page.getByRole("heading", { name: "已归档" })).toBeVisible();
  await expect(page.getByText("E2E active")).toBeVisible();
});
