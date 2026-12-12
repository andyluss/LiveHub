import { expect, test } from "@playwright/test";
import { resolve } from "node:path";

const preview = resolve("../../design/preview/index.html");

test("keeps the Quiet Instrument color tokens stable", async ({ page }) => {
  await page.goto(`file://${preview}`);
  await page.addStyleTag({
    content: ".swatches .swatch-meta { visibility: hidden; } .swatches { width: 760px; }",
  });

  await expect(page.locator(".swatches")).toHaveScreenshot("token-swatches.png");
});
