import { expect, test } from "@playwright/test";

test("cycles theme auto, light and dark", async ({ page }) => {
  await page.goto("/");

  const themeButton = page.getByRole("button", { name: /切换主题/ });
  await expect(themeButton).toHaveText("主题·自动");

  await themeButton.click();
  await expect(themeButton).toHaveText("主题·浅色");
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");

  await themeButton.click();
  await expect(themeButton).toHaveText("主题·深色");
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");

  await themeButton.click();
  await expect(themeButton).toHaveText("主题·自动");
});
