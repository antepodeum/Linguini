import { expect, test } from "@playwright/test";

test("locale changes translate the form without resetting its fields", async ({ page }, { project }) => {
  const locale = project.name;
  const other = locale === "en" ? "fr" : "en";
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.goto("/" + locale + "/contact");
  const name = page.locator("#name");
  const topic = page.locator("#topic");
  await name.fill("Ada");
  await topic.selectOption("methodologyQuestion");
  for (const language of [other, locale, other]) {
    await page.locator("header select").selectOption(language);
    await expect(page.locator("html")).toHaveAttribute("lang", language);
    await expect(topic.locator('option[value="bugReport"]')).toHaveText(
      language === "en" ? "Bug Report" : "Rapport de bug",
    );
    await expect(name).toHaveValue("Ada");
    await expect(topic).toHaveValue("methodologyQuestion");
  }
  expect(errors).toEqual([]);
});
