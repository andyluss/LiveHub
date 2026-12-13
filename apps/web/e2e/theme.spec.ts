import { expect, test } from "@playwright/test";

async function openExperience(page: import("@playwright/test").Page) {
  await page.locator(".experience-trigger").click();
  return page.getByRole("dialog", { name: "体验设置" });
}

test("switches theme auto, light and dark from experience", async ({ page }) => {
  await page.goto("/");
  const trigger = page.locator(".experience-trigger");
  await expect(trigger).toContainText("自动");

  const activeTab = page.getByRole("button", { name: /^活跃/ });
  await expect(activeTab).toHaveCSS("color", "rgb(255, 255, 255)");

  const panel = await openExperience(page);
  await panel.getByRole("button", { name: /^浅色/ }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");

  await panel.getByRole("button", { name: /^深色/ }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");

  await panel.getByRole("button", { name: /^自动/ }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
});

test("switches palette and persists it from experience", async ({ page }) => {
  await page.goto("/");
  const trigger = page.locator(".experience-trigger");
  await expect(trigger).toContainText("LiveHub");

  const panel = await openExperience(page);
  await panel.getByRole("button", { name: /^Nord/ }).click();
  await expect(page.locator("html")).toHaveAttribute("data-palette", "nord");

  await page.reload();
  await expect(trigger).toContainText("Nord");
  await expect(page.locator("html")).toHaveAttribute("data-palette", "nord");
});
