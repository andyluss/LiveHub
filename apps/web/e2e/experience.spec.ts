import { expect, test } from "@playwright/test";

test("combines density and liveliness in the experience control", async ({ page }) => {
  await page.goto("/");
  const trigger = page.locator(".experience-trigger");
  await expect(trigger).toContainText("舒适");
  await expect(trigger).toContainText("安静");

  await trigger.click();
  const panel = page.getByRole("dialog", { name: "体验设置" });
  await expect(panel).toBeVisible();
  await panel.getByRole("button", { name: /^紧凑/ }).click();
  await panel.getByRole("button", { name: /^活泼/ }).click();

  await expect(page.locator("html")).toHaveAttribute("data-density", "compact");
  await expect(page.locator("html")).toHaveAttribute("data-liveliness", "lively");
  await expect
    .poll(() => page.locator("body").evaluate((el) => getComputedStyle(el).backgroundImage))
    .toContain("radial-gradient");

  await page.reload();
  await expect(trigger).toContainText("紧凑");
  await expect(trigger).toContainText("活泼");
  await trigger.click();
  await panel.getByRole("button", { name: /^安静/ }).click();
  await expect(page.locator("html")).toHaveAttribute("data-liveliness", "calm");
});
