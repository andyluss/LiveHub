import { expect, test } from "@playwright/test";

test("applies retro-futurism palettes", async ({ page }) => {
  await page.goto("/");
  await page.locator(".experience-trigger").click();
  const panel = page.getByRole("dialog", { name: "体验设置" });

  const palettes = [
    ["蒸汽朋克", "steampunk"],
    ["柴油朋克", "dieselpunk"],
    ["原子朋克", "atompunk"],
    ["赛博朋克", "cyberpunk"],
    ["磁带未来主义", "cassette-futurism"],
    ["太空未来主义", "space-futurism"],
    ["合成器浪潮", "synthwave"],
    ["蒸汽波", "vaporwave"],
    ["Y2K 美学", "y2k"],
    ["Frutiger Aero 美学", "frutiger-aero"],
  ] as const;

  for (const [label, id] of palettes) {
    await panel.getByRole("button", { name: label, exact: true }).click();
    await expect(page.locator("html")).toHaveAttribute("data-palette", id);
  }
});
