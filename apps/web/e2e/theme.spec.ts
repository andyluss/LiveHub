import { expect, test } from "@playwright/test";

test("cycles theme auto, light and dark", async ({ page }) => {
  await page.goto("/");

  const themeButton = page.getByRole("button", { name: /切换主题/ });
  await expect(themeButton).toHaveText("主题·自动");

  const activeTab = page.getByRole("button", { name: "活跃" });
  await expect(activeTab).toHaveCSS("color", "rgb(255, 255, 255)");

  await themeButton.click();
  await expect(themeButton).toHaveText("主题·浅色");
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");

  await themeButton.click();
  await expect(themeButton).toHaveText("主题·深色");
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");

  await themeButton.click();
  await expect(themeButton).toHaveText("主题·自动");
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
