import { expect, test } from "@playwright/test";
import { spawn, type ChildProcess } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, rmSync } from "node:fs";
import path from "node:path";

const port = 18990;
const baseURL = `http://127.0.0.1:${port}`;
const vault = path.resolve("../../.tmp/playwright-real-vault");
const binary = path.resolve("../../target/debug/livehubd");
let daemon: ChildProcess | null = null;

async function waitForHealth(): Promise<void> {
  for (let attempt = 0; attempt < 100; attempt += 1) {
    try {
      const response = await fetch(`${baseURL}/health`);
      if (response.ok) return;
    } catch {
      // daemon is still starting
    }
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  throw new Error("livehubd did not become healthy");
}

test.describe("real daemon", () => {
  test.beforeAll(async () => {
    test.skip(!existsSync(binary), `daemon binary not found at ${binary}`);
    rmSync(vault, { recursive: true, force: true });
    mkdirSync(vault, { recursive: true });
    daemon = spawn(binary, [], {
      env: {
        ...process.env,
        LIVEHUB_VAULT: vault,
        LIVEHUB_WEB_DIR: path.resolve("dist"),
        LIVEHUB_ADDR: `127.0.0.1:${port}`,
        LIVEHUB_PLUGINS_DIR: path.resolve("../../extensions"),
        LIVEHUB_CHROME_ROOT: path.resolve("e2e/fixtures/chrome-bookmarks"),
        RUST_LOG: "warn",
      },
      stdio: "ignore",
    });
    await waitForHealth();
  });

  test.afterAll(async () => {
    const process = daemon;
    daemon = null;
    if (process && process.exitCode === null) {
      process.kill("SIGTERM");
      await new Promise<void>((resolve) => {
        const timer = setTimeout(resolve, 3_000);
        process.once("exit", () => {
          clearTimeout(timer);
          resolve();
        });
      });
    }
    rmSync(vault, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 });
  });

  test("creates an item through the capture form", async ({ page }) => {
    await page.goto(baseURL);
    await page.locator("#title").fill("UI created card");
    const block = page.locator(".block-input").first();
    await block.fill("Body typed before adding a block");
    await expect(block).toHaveValue("Body typed before adding a block");
    await page.getByRole("button", { name: "保存条目" }).click();

    await expect(page.getByText("UI created card")).toBeVisible();
    await expect(page.locator("#title")).toHaveValue("");
    await expect(page.locator("#title")).toBeFocused();

    await page.getByRole("button", { name: "删除", exact: true }).first().click();
    await expect(page.locator(".confirm-dialog")).toBeVisible();
    await page.getByRole("button", { name: "移入回收站", exact: true }).click();
    await expect(page.getByText("UI created card")).toHaveCount(0);
  });

  test("counts lifecycle facets across all lifecycles", async ({ page }) => {
    const token = readFileSync(path.join(vault, "session-token"), "utf8").trim();
    const call = async <T>(method: string, params: Record<string, unknown>): Promise<T> => {
      const response = await fetch(`${baseURL}/rpc`, {
        method: "POST",
        headers: {
          "content-type": "application/json",
          Authorization: `Bearer ${token}`,
        },
        body: JSON.stringify({ jsonrpc: "2.0", id: method, method, params }),
      });
      expect(response.ok).toBeTruthy();
      const payload = (await response.json()) as { result: T; error?: unknown };
      expect(payload.error).toBeUndefined();
      return payload.result;
    };
    const create = async (title: string) =>
      call<{ id: string; version: number }>("items.create", { title, body: "" });

    const active = await create("Facet active");
    const archived = await create("Facet archived");
    const trashed = await create("Facet trashed");
    await call("items.archive", { id: archived.id, expected_version: archived.version });
    await call("items.trash", { id: trashed.id, expected_version: trashed.version });

    const facets = await call<{ lifecycle: { value: string; count: number }[] }>(
      "items.facets",
      { lifecycle: "active" },
    );
    for (const lifecycle of ["active", "archived", "trashed"]) {
      const items = await call<unknown[]>("items.list", { lifecycle });
      const count = facets.lifecycle.find((facet) => facet.value === lifecycle)?.count;
      expect(count).toBe(items.length);
    }

    await page.goto(baseURL);
    await page.getByRole("button", { name: /^全部/ }).click();
    await expect(page.getByText("Facet active")).toBeVisible();
    await expect(page.getByText("Facet archived")).toBeVisible();
    await expect(page.getByText("Facet trashed")).toBeVisible();
  });

  test("uses a custom prompt for saved views", async ({ page }) => {
    await page.goto(baseURL);
    await page.getByRole("button", { name: "保存当前视图", exact: true }).click();
    const dialog = page.locator(".prompt-dialog");
    await expect(dialog).toBeVisible();
    await dialog.locator("#prompt-input").fill("E2E 视图");
    await dialog.getByRole("button", { name: "保存视图", exact: true }).click();
    await expect(dialog).toHaveCount(0);
    await expect(page.locator("p.status").getByText("已保存视图 “E2E 视图”")).toBeVisible();
  });

  test("opens activity and audit from the activity column", async ({ page }) => {
    await page.goto(baseURL);
    await page.locator(".activity-trigger").click();
    const dialog = page.locator(".activity-dialog");
    await expect(dialog).toBeVisible();
    await expect(dialog.getByRole("heading", { name: "活动 / 审计" })).toBeVisible();
    await expect(dialog.getByRole("button", { name: "校验链" })).toBeVisible();
    await dialog.getByRole("button", { name: "关闭" }).click();
    await expect(dialog).toHaveCount(0);
  });

  test("opens data maintenance from the activity column", async ({ page }) => {
    await page.goto(baseURL);
    await page.locator(".data-trigger").click();
    const dialog = page.locator(".maintenance-dialog");
    await expect(dialog).toBeVisible();
    await expect(dialog.getByRole("heading", { name: "数据主权、同步与维护" })).toBeVisible();
    await dialog.getByRole("button", { name: "关闭" }).click();
    await expect(dialog).toHaveCount(0);
  });

  test("shows total events while listing only recent events", async ({ page }) => {
    const token = readFileSync(path.join(vault, "session-token"), "utf8").trim();
    const call = async <T>(method: string, params: Record<string, unknown>): Promise<T> => {
      const response = await fetch(`${baseURL}/rpc`, {
        method: "POST",
        headers: {
          "content-type": "application/json",
          Authorization: `Bearer ${token}`,
        },
        body: JSON.stringify({ jsonrpc: "2.0", id: method, method, params }),
      });
      const payload = (await response.json()) as { result: T; error?: unknown };
      expect(payload.error).toBeUndefined();
      return payload.result;
    };
    for (let index = 0; index < 31; index += 1) {
      await call("items.create", { title: `Event volume ${index}`, body: "" });
    }
    const stats = await call<{ events: number }>("data.stats", {});
    await page.goto(baseURL);
    const trigger = page.locator(".activity-trigger");
    await expect(trigger.locator(".utility-trigger-count")).toHaveText(String(stats.events));
    await trigger.click();
    const dialog = page.locator(".activity-dialog");
    await expect(dialog).toContainText(`${stats.events}事件总数`);
    await expect(dialog).toContainText("下方显示最近 30 条");
    await expect(dialog).toContainText(`共 ${stats.events} 条`);
  });

  test("saves and cancels edits from the editing bar", async ({ page }) => {
    await page.goto(baseURL);
    await page.locator("#title").fill("Editing bar item");
    await page.getByRole("button", { name: "保存条目" }).click();

    let card = page.locator(".item").filter({ hasText: "Editing bar item" });
    await card.getByRole("button", { name: "编辑", exact: true }).click();
    await page.locator("#title").fill("Editing bar updated");
    await page.locator(".editing-note").getByRole("button", { name: "保存修改" }).click();
    await expect(page.locator(".item").filter({ hasText: "Editing bar updated" })).toBeVisible();
    await expect(page.locator(".editing-note")).toHaveCount(0);

    card = page.locator(".item").filter({ hasText: "Editing bar updated" });
    await card.getByRole("button", { name: "编辑", exact: true }).click();
    await page.locator("#title").fill("Unsaved editing change");
    await page.locator(".capture-actions").getByRole("button", { name: "取消编辑" }).click();
    const confirm = page.locator(".confirm-dialog");
    await expect(confirm).toBeVisible();
    await expect(confirm.getByRole("button", { name: "继续编辑" })).toBeVisible();
    await confirm.getByRole("button", { name: "继续编辑" }).click();
    await expect(confirm).toHaveCount(0);
    await expect(page.locator(".editing-note")).toBeVisible();

    await page.locator(".editing-note").getByRole("button", { name: "取消编辑" }).click();
    await expect(confirm).toBeVisible();
    await confirm.getByRole("button", { name: "取消编辑" }).click();
    await expect(confirm).toHaveCount(0);
    await expect(page.locator(".editing-note")).toHaveCount(0);
    await expect(page.locator("#title")).toHaveValue("");
    await expect(page.getByText("Editing bar updated")).toBeVisible();
  });

  test("moves collections to the right rail and opens a roomy picker", async ({ page }) => {
    await page.goto(baseURL);
    await page.getByLabel("新集合名称").fill("picker-e2e");
    await page.getByRole("button", { name: "创建", exact: true }).click();
    const panel = page.locator(".activity-column .collection-panel");
    await expect(panel).toBeVisible();
    await expect(panel.locator(".collection-row").filter({ hasText: "picker-e2e" })).toBeVisible();
    await expect(page.locator(".capture .collection-row")).toHaveCount(0);

    await page.locator("#title").fill("Picker item");
    await page.getByRole("button", { name: "保存条目" }).click();
    const card = page.locator(".item").filter({ hasText: "Picker item" });
    await card.getByRole("button", { name: "编辑", exact: true }).click();
    await page.locator("#collections").click();
    const picker = page.locator(".collection-picker-panel");
    await expect(picker).toBeVisible();
    const box = await picker.boundingBox();
    expect(box?.width ?? 0).toBeGreaterThan(300);
    await picker.getByRole("checkbox", { name: "picker-e2e" }).check();
    await expect(page.locator("#collections")).toHaveValue("picker-e2e");
    await picker.getByRole("button", { name: "完成" }).click();
    await page.locator("#capture-form").getByRole("button", { name: "保存修改" }).first().click();
    await expect(card).toContainText("picker-e2e");
  });

  test("opens the declarative Chrome bookmarks plugin and shows a read-only report", async ({ page }) => {
    await page.goto(baseURL);
    const trigger = page.getByRole("button", { name: /Chrome 书签/ });
    await expect(trigger).toBeVisible();
    await trigger.click();
    const dialog = page.locator(".plugin-dialog");
    await expect(dialog).toBeVisible();
    await dialog.getByRole("button", { name: "扫描书签" }).click();
    const summary = dialog.locator(".plugin-summary-grid");
    await expect(summary).toContainText("4");
    await expect(summary).toContainText("重复 URL 组");
    await expect(dialog).toContainText("Personal");
    await expect(dialog).toContainText("javascript");
    await expect(dialog).toContainText("https://example.com/a?<redacted>");
  });

  test("stages Chrome bookmarks idempotently through the plugin action", async () => {
    const token = readFileSync(path.join(vault, "session-token"), "utf8").trim();
    const call = async <T>(method: string, params: Record<string, unknown>): Promise<T> => {
      const response = await fetch(`${baseURL}/rpc`, {
        method: "POST",
        headers: {
          "content-type": "application/json",
          Authorization: `Bearer ${token}`,
        },
        body: JSON.stringify({ jsonrpc: "2.0", id: method, method, params }),
      });
      expect(response.ok).toBeTruthy();
      const payload = (await response.json()) as { result: T; error?: unknown };
      expect(payload.error).toBeUndefined();
      return payload.result;
    };
    const run = () =>
      call<{
        result: { total: number; inserted: number; updated: number; skipped: number };
      }>("plugins.run", { plugin_id: "chrome-bookmarks", action: "import", params: {} });
    const first = await run();
    expect(first.result.total).toBe(4);
    expect(first.result.inserted).toBe(4);
    const second = await run();
    expect(second.result.inserted).toBe(0);
    expect(second.result.updated).toBe(4);
    const staged = await call<{ bookmarks: { title: string }[] }>("bookmarks.list", {
      limit: 10,
    });
    expect(staged.bookmarks).toHaveLength(4);
    expect(staged.bookmarks.some((bookmark) => bookmark.title === "Script")).toBe(true);
  });

  test("reviews, filters and promotes staged bookmarks", async ({ page }) => {
    const token = readFileSync(path.join(vault, "session-token"), "utf8").trim();
    const response = await fetch(`${baseURL}/rpc`, {
      method: "POST",
      headers: {
        "content-type": "application/json",
        Authorization: `Bearer ${token}`,
      },
      body: JSON.stringify({
        jsonrpc: "2.0",
        id: "stage",
        method: "plugins.run",
        params: { plugin_id: "chrome-bookmarks", action: "import", params: {} },
      }),
    });
    expect(response.ok).toBeTruthy();

    await page.goto(baseURL);
    await page.getByRole("button", { name: /Chrome 书签/ }).click();
    const dialog = page.locator(".plugin-dialog");
    await dialog.getByRole("tab", { name: "书签暂存库" }).click();
    await expect(dialog.locator(".bookmark-row")).toHaveCount(4);
    await dialog.getByLabel("只看重复 URL").check();
    await expect(dialog.locator(".bookmark-row")).toHaveCount(2);
    await dialog.getByLabel("只看重复 URL").uncheck();

    const row = dialog
      .locator(".bookmark-row")
      .filter({ has: page.getByText("B", { exact: true }) });
    await row.getByRole("checkbox").check();
    await dialog.getByLabel("目标标签").fill("retro, bookmark");
    await dialog.getByLabel("目标集合").fill("reading");
    await dialog.getByRole("button", { name: "保存分类" }).click();
    await expect(dialog).toContainText("已更新 1 条书签");
    await row.getByRole("checkbox").check();
    await dialog.getByRole("button", { name: "提升为条目" }).click();
    await expect(dialog).toContainText("已提升 1 条");
    const item = page
      .locator(".item")
      .filter({ has: page.locator("h3", { hasText: /^B$/ }) });
    await expect(item.locator(".source-badge")).toBeVisible();
    await expect(item).toContainText("#retro");
    await expect(item).toContainText("reading");
  });

  test("opens detailed capture with metadata and relations", async ({ page }) => {
    await page.goto(baseURL);
    await page.locator("#title").fill("Detailed capture target");
    await page.getByRole("button", { name: "保存条目" }).click();

    await page.getByRole("button", { name: "打开详细信息捕获" }).click();
    const dialog = page.locator(".capture-dialog");
    await expect(dialog).toBeVisible();
    await expect(dialog.locator("#tags")).toBeVisible();
    await expect(dialog.locator("#collections")).toBeVisible();
    await dialog.locator("#title").fill("Detailed capture item");
    await dialog.locator("#tags").fill("detailed, rich");
    await dialog.locator("#collections").fill("capture");
    await dialog.getByLabel("关系目标").selectOption({ label: "Detailed capture target" });
    await dialog.getByRole("button", { name: "添加", exact: true }).click();
    await dialog.getByRole("button", { name: "保存条目" }).click();

    await expect(dialog).toHaveCount(0);
    const card = page.locator(".item").filter({ hasText: "Detailed capture item" });
    await expect(card).toContainText("#detailed");
    await expect(card).toContainText("capture");
    await expect(card).toContainText("related_to");
  });

  test("uploads and renders images and attachments", async ({ page }) => {
    const png = Buffer.from(
      "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=",
      "base64",
    );
    const gif = Buffer.from(
      "R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAUwAOw==",
      "base64",
    );
    const largePdf = Buffer.alloc(2 * 1024 * 1024 + 1024, 0x20);
    await page.goto(baseURL);
    await page.locator("#title").fill("Media item");
    await page.locator("#asset").setInputFiles([
      { name: "pixel.png", mimeType: "image/png", buffer: png },
      { name: "animation.gif", mimeType: "image/gif", buffer: gif },
      {
        name: "notes.pdf",
        mimeType: "application/pdf",
        buffer: Buffer.from("%PDF-1.4\n%%EOF"),
      },
      { name: "large.pdf", mimeType: "application/pdf", buffer: largePdf },
    ]);
    await expect(page.locator(".media-edit-preview img")).toHaveCount(2);
    await expect(page.getByRole("link", { name: "下载 notes.pdf" })).toBeVisible();
    await expect(page.getByRole("link", { name: "下载 large.pdf" })).toBeVisible();
    await page.getByRole("button", { name: "保存条目" }).click();

    const card = page.locator(".item").filter({ hasText: "Media item" });
    await expect(card.locator(".item-media-image img")).toHaveCount(2);
    await expect(card.getByRole("link", { name: "下载 notes.pdf" })).toBeVisible();
    await expect(card.getByRole("link", { name: "下载 large.pdf" })).toBeVisible();
    await expect
      .poll(() =>
        card.locator(".item-media-image img").nth(1).evaluate(
          (image) => (image as HTMLImageElement).naturalWidth,
        ),
      )
      .toBeGreaterThan(0);
    await card.locator(".item-media-image").first().click();
    await expect(page.locator(".media-lightbox")).toBeVisible();
    await page.locator(".media-lightbox").getByRole("button", { name: "关闭" }).click();
    await expect(page.locator(".media-lightbox")).toHaveCount(0);

    await card.getByRole("button", { name: "编辑", exact: true }).click();
    await expect(page.locator(".media-edit-preview img")).toHaveCount(2);
    await expect(
      page.locator("#capture-form").getByRole("link", { name: "下载 large.pdf" }),
    ).toBeVisible();
  });

  test("rejects a duplicate collection name with an inline message", async ({ page }) => {
    await page.goto(baseURL);
    const input = page.getByLabel("新集合名称");
    await input.fill("duplicate-e2e");
    await page.getByRole("button", { name: "创建", exact: true }).click();
    await expect(page.locator(".collection-row").getByText("duplicate-e2e", { exact: true })).toBeVisible();

    await input.fill("duplicate-e2e");
    await page.getByRole("button", { name: "创建", exact: true }).click();
    await expect(page.getByRole("alert")).toHaveText("该集合名称已存在，请换一个名称。");
    await expect(input).toHaveValue("duplicate-e2e");
  });

  test("keeps the error banner visible while scrolling", async ({ page }) => {
    await page.goto(baseURL);
    for (const name of ["rename-a", "rename-b"]) {
      await page.getByLabel("新集合名称").fill(name);
      await page.getByRole("button", { name: "创建", exact: true }).click();
      await expect(
        page.locator(".collection-row").filter({ hasText: name }),
      ).toBeVisible();
    }

    const row = page.locator(".collection-row").filter({ hasText: "rename-b" });
    await row.getByRole("button", { name: "改名" }).click();
    const prompt = page.locator(".prompt-dialog");
    await prompt.locator("#prompt-input").fill("rename-a");
    await prompt.getByRole("button", { name: "保存名称" }).click();

    const banner = page.locator(".floating-error");
    await expect(banner).toBeVisible();
    await page.setViewportSize({ width: 1280, height: 500 });
    await page.evaluate(() => window.scrollTo(0, 1000));
    const box = await banner.boundingBox();
    expect(box?.y ?? 999).toBeLessThan(40);
    await page.getByRole("button", { name: "关闭错误提示" }).click();
    await expect(banner).toHaveCount(0);
  });

  test("filters by collection name and clears the active filter", async ({ page }) => {
    await page.goto(baseURL);
    await page.getByLabel("新集合名称").fill("collection-e2e");
    await page.getByRole("button", { name: "创建", exact: true }).click();

    for (const title of ["Collection item", "Other item"]) {
      await page.locator("#title").fill(title);
      await page.getByRole("button", { name: "保存条目" }).click();
      await page.waitForTimeout(200);
    }

    const card = page.locator(".item").filter({ hasText: "Collection item" });
    await card.getByRole("button", { name: "编辑", exact: true }).click();
    await page.locator("#collections").fill("collection-e2e");
    await page.locator("#capture-form").getByRole("button", { name: "保存修改" }).click();
    await expect(card).toBeVisible();
    await expect(
      page.locator(".collection-row").filter({ hasText: "collection-e2e" }).locator(".collection-count"),
    ).toHaveText("1");

    await page.getByLabel("新集合名称").fill("empty-e2e");
    await page.getByRole("button", { name: "创建", exact: true }).click();
    await expect(
      page.locator(".collection-row").filter({ hasText: "empty-e2e" }).locator(".collection-count"),
    ).toHaveText("0");

    await page.getByRole("combobox", { name: "集合筛选" }).click();
    await expect(page.getByText("collection-e2e (1)", { exact: true })).toBeVisible();
    await expect(page.getByRole("listbox").getByText("empty-e2e", { exact: true })).toHaveCount(0);
    await page.getByText("collection-e2e (1)", { exact: true }).last().click();
    await expect(page.getByRole("button", { name: "移除集合筛选 collection-e2e" })).toBeVisible();
    await expect(card).toBeVisible();
    await expect(
      page.locator(".item").filter({ hasText: "Other item" }),
    ).toHaveCount(0);

    await page.getByRole("button", { name: "清除全部" }).click();
    await expect(page.getByRole("button", { name: "移除集合筛选 collection-e2e" })).toHaveCount(0);
    await expect(
      page.locator(".item").filter({ hasText: "Other item" }),
    ).toBeVisible();
  });

  test("filters by tag and clears the active filter", async ({ page }) => {
    await page.goto(baseURL);
    await page.locator("#title").fill("Tag filter item");
    await page.getByRole("button", { name: "保存条目" }).click();
    const card = page.locator(".item").filter({ hasText: "Tag filter item" });
    await expect(card).toBeVisible();
    await card.getByRole("button", { name: "编辑", exact: true }).click();
    await page.locator("#tags").fill("rust");
    await page.locator("#capture-form").getByRole("button", { name: "保存修改" }).click();
    await expect(card).toBeVisible();

    await page.getByRole("combobox", { name: "标签筛选" }).click();
    await page.getByText("#rust (1)", { exact: true }).last().click();
    await expect(page.getByRole("button", { name: "移除标签筛选 rust" })).toBeVisible();
    await expect(card).toBeVisible();
    await page.getByRole("button", { name: "清除全部" }).click();
    await expect(page.getByRole("button", { name: "移除标签筛选 rust" })).toHaveCount(0);
    await expect(card).toBeVisible();

    await page.getByRole("button", { name: "看板" }).click();
    await page.getByRole("combobox", { name: "分组" }).click();
    await page.getByText("标签", { exact: true }).last().click();
    await expect(page.getByRole("heading", { name: "rust" })).toBeVisible();
    await expect(page.getByRole("heading", { name: "已归档" })).toHaveCount(0);
    await expect(page.getByRole("checkbox", { name: "显示 #rust 列" })).toBeVisible();
  });

  test("creates an item through RPC and archives it by dragging", async ({ page }) => {
    const token = readFileSync(path.join(vault, "session-token"), "utf8").trim();
    const create = await fetch(`${baseURL}/rpc`, {
      method: "POST",
      headers: {
        "content-type": "application/json",
        Authorization: `Bearer ${token}`,
      },
      body: JSON.stringify({
        jsonrpc: "2.0",
        id: "create",
        method: "items.create",
        params: { title: "Real daemon card", body: "from real daemon" },
      }),
    });
    expect(create.ok).toBeTruthy();

    await page.goto(baseURL);
    await page.getByRole("button", { name: "看板" }).click();
    const card = page.getByText("Real daemon card").locator("..");
    await expect(card).toBeVisible();
    const archivedColumn = page
      .getByRole("heading", { name: "已归档" })
      .locator("..")
      .locator("..");
    await card.dragTo(archivedColumn);
    await expect(card).toBeVisible();

    await expect
      .poll(async () => {
        const response = await fetch(`${baseURL}/rpc`, {
          method: "POST",
          headers: {
            "content-type": "application/json",
            Authorization: `Bearer ${token}`,
          },
          body: JSON.stringify({
            jsonrpc: "2.0",
            id: "list",
            method: "items.list",
            params: { lifecycle: "archived" },
          }),
        });
        const payload = (await response.json()) as {
          result?: { title: string }[];
        };
        return payload.result?.map((item) => item.title) ?? [];
      })
      .toContain("Real daemon card");
  });
});
