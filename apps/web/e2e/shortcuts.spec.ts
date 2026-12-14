import { expect, test } from "@playwright/test";

test("closes the shortcut panel on outside click and Escape", async ({ page }) => {
  await page.goto("/");
  const details = page.locator(".shortcut-settings");
  const summary = details.locator("summary");
  const panel = details.locator(".shortcut-panel");

  await summary.click();
  await expect(panel).toBeVisible();
  await page.locator(".main-head h2").click();
  await expect(panel).toBeHidden();

  await summary.click();
  await expect(panel).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(panel).toBeHidden();
});
