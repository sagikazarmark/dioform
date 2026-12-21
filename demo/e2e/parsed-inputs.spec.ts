import { expect, openExample, stateValue, test } from "./fixtures";

test("decimal edits preserve the caret and update cents before blur", async ({ page }) => {
  const demo = await openExample(page, "/parsed");
  const price = demo.getByLabel("Unit price: dollars in, cents stored");
  const cents = stateValue(demo, "unit_price_cents: u32");
  await price.selectText();
  for (const text of ["1", "1.", "1.0", "1.05"]) {
    await price.press(text.slice(-1));
    // Let the controlled input rerender before inspecting the caret or pressing the next key.
    await page.evaluate(() => new Promise<void>((resolve) =>
      requestAnimationFrame(() => requestAnimationFrame(() => resolve())),
    ));
    await expect(price).toHaveValue(text);
    await expect(price).toHaveJSProperty("selectionStart", text.length);
    await expect(price).toHaveJSProperty("selectionEnd", text.length);
    await expect(cents).toHaveText(text === "1.05" ? "105" : "100");
  }
  await price.press("Backspace");
  await expect(cents).toHaveText("100");
  await expect(price).toHaveValue("1.0");
  await price.blur();
  await expect(price).toHaveValue("1.00");
});
