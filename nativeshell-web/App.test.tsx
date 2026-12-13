import { expect, open, test } from "nsh/test";

test("adds products and clears the basket", async () => {
  const app = await open("./App.tsx");
  await app.press("Blood orange");
  await app.press("Sourdough");
  expect(app.texts()).toContain("$7.79");
  await app.press("View basket  ·  2");
  await app.press("Empty");
  expect(app.texts()).toContain("$0.00");
});
