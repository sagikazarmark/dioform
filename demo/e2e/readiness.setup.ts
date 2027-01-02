import { expect, test, waitForHydration } from "./fixtures";

test("application starts and hydrates", async ({ page }) => {
  const response = await page.goto("/", { waitUntil: "commit" });
  expect(response?.status()).toBe(200);
  expect(await response?.text()).toContain("<title>dioform demo</title>");
  await waitForHydration(page, 60_000);
});
