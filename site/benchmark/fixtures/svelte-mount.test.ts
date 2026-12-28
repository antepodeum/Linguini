import { expect, test } from "@playwright/test";

const messages = async (code: string) => (await import("./generated/locales/" + code + "/main.js")).main;

test("the Home mount marker includes the translated heading and table", async ({ page }, { project }) => {
  const locale = project.name;
  await page.addInitScript(() => {
    const mark = performance.mark.bind(performance);
    performance.mark = (name, options) => {
      if (name === "hydration_end") {
        document.documentElement.dataset.heading = document.querySelector("h1")?.textContent?.trim() ?? "";
        document.documentElement.dataset.table = String(!!document.querySelector("table"));
      }
      return mark(name, options);
    };
  });
  await page.goto("/" + locale);
  await expect(page.locator("html")).toHaveAttribute("data-heading", (await messages(locale)).home_hero_title);
  await expect(page.locator("html")).toHaveAttribute("data-table", "true");
});

test("a cached route renders in the current locale after switching away", async ({ page }, { project }) => {
  const locale = project.name;
  const other = locale === "en" ? "fr" : "en";
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  const title = page.locator("h1").first();
  await page.goto("/" + locale + "/about");
  await expect(title).toHaveText((await messages(locale)).about_header_title);
  await page.locator(`header a[href="/${locale}"]`).first().click();
  await expect(title).toHaveText((await messages(locale)).home_hero_title);
  await page.locator("header select").first().selectOption(other);
  await expect(title).toHaveText((await messages(other)).home_hero_title);
  await page.locator(`header a[href="/${other}/about"]`).click();
  await expect(title).toHaveText((await messages(other)).about_header_title);
  await page.locator("header select").first().selectOption(locale);
  await expect(title).toHaveText((await messages(locale)).about_header_title);
  expect(errors).toEqual([]);
});
