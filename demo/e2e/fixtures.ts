import { expect, type Locator, type Page } from "@playwright/test";
import { test as base } from "./browser-health";

export const test = base.extend({ strictNetwork: true });

export async function openExample(page: Page, path: string) {
  const response = await page.goto(path);
  expect(response?.status()).toBe(200);
  await waitForHydration(page);

  const demo = page.getByRole("region", { name: "Example demo" });
  await expect(demo).toHaveCount(1);

  return demo;
}

export function stateValue(demo: Locator, label: string) {
  return demo
    .locator("dt")
    .filter({ hasText: label })
    .locator("xpath=following-sibling::dd[1]");
}

export async function waitForHydration(page: Page, timeout = 10_000) {
  await expect(page.locator('[data-demo-hydrated="true"]')).toBeVisible({
    timeout,
  });

  // Dioxus can briefly retain the SSR tree beside the hydrated client tree.
  await expect(page.locator("[data-demo-hydrated]")).toHaveCount(1, {
    timeout,
  });
}

export { expect };
