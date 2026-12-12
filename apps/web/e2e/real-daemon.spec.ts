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
        RUST_LOG: "warn",
      },
      stdio: "ignore",
    });
    await waitForHealth();
  });

  test.afterAll(() => {
    daemon?.kill("SIGTERM");
    daemon = null;
    rmSync(vault, { recursive: true, force: true });
  });

  test("creates an item through the capture form", async ({ page }) => {
    await page.goto(baseURL);
    await page.locator("#title").fill("UI created card");
    await page.getByRole("button", { name: "保存条目" }).click();

    await expect(page.getByText("UI created card")).toBeVisible();
    await expect(page.locator("#title")).toHaveValue("");

    await page.getByRole("button", { name: "删除", exact: true }).first().click();
    await expect(page.locator(".confirm-dialog")).toBeVisible();
    await page.getByRole("button", { name: "移入回收站", exact: true }).click();
    await expect(page.getByText("UI created card")).toHaveCount(0);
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
