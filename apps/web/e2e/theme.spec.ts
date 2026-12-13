import { expect, test } from "@playwright/test";

test("switches theme auto, light and dark", async ({ page }) => {
  await page.goto("/");

  const theme = page.getByRole("combobox", { name: "主题", exact: true });
  await expect(theme).toContainText("自动");

  const activeTab = page.getByRole("button", { name: "活跃" });
  await expect(activeTab).toHaveCSS("color", "rgb(255, 255, 255)");

  await theme.click();
  await page.getByText("浅色", { exact: true }).last().click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");

  await theme.click();
  await page.getByText("深色", { exact: true }).last().click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");

  await theme.click();
  await page.getByText("自动", { exact: true }).last().click();
});

test("switches palette and persists it", async ({ page }) => {
  await page.goto("/");
  const palette = page.getByLabel("配色");
  await expect(palette).toHaveText(/LiveHub/);

  await palette.click();
  await page.getByText("Nord", { exact: true }).last().click();
  await expect(page.locator("html")).toHaveAttribute("data-palette", "nord");

  await page.reload();
  await expect(page.getByLabel("配色")).toHaveText(/Nord/);
  await expect(page.locator("html")).toHaveAttribute("data-palette", "nord");
});
