import { expect, openExample, test } from "./fixtures";

test("progressive preflight blocks, then the browser posts each registry value once", async ({
  page,
}) => {
  const demo = await openExample(page, "/submit/browser");
  const submit = demo.getByRole("button", { name: "Send browser POST" });
  const name = demo.getByLabel("Display name");
  const receipt = demo
    .frameLocator('iframe[title="Browser POST receipt"]')
    .locator("body");
  const posts: string[] = [];
  page.on("request", (request) => {
    if (request.method() === "POST") posts.push(request.url());
  });

  await name.fill("Al");
  await submit.click();
  await expect(demo.getByRole("status")).toContainText(
    "Preflight blocked the POST",
  );
  await expect(demo.getByText("Use at least three characters.")).toBeVisible();
  await expect(receipt).toHaveText("No POST received yet.");
  expect(posts).toEqual([]);

  await name.fill("Ada & Zoë");
  await demo.getByRole("radio", { name: "Remote" }).click();
  const received = page.waitForResponse(
    (response) =>
      new URL(response.url()).pathname === "/api/browser-post" &&
      response.request().method() === "POST",
  );
  await submit.click();
  const response = await received;
  expect(response.status()).toBe(200);
  expect(response.request().isNavigationRequest()).toBe(true);
  // Keep the entries as pairs: converting to an object would hide duplicate names.
  const fields = new URLSearchParams(response.request().postData()!);
  expect([...fields]).toEqual([
    ["displayName", "Ada & Zoë"],
    ["attendanceMode", "remote"],
  ]);
  await expect(receipt).toHaveText(
    "displayName: Ada & Zoë\nattendanceMode: remote",
  );
  expect(posts).toEqual([response.url()]);
});
