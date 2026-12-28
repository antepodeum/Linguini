import { expect, test } from "@playwright/test";

for (const outcome of ["success", "back", "failure"] as const) {
  test("a pending locale switch keeps the current messages on " + outcome, async ({ page }, { project }) => {
    test.setTimeout(20_000);
    const locale = project.name;
    const other = locale === "en" ? "fr" : "en";
    const label = async (code: string) =>
      (await import("./generated/locales/" + code + "/hero.js")).hero.hero_view_results;
    const original = page.getByRole("button", { name: await label(locale), exact: true });
    const translated = page.getByRole("button", { name: await label(other), exact: true });
    const language = page.locator("html");
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    const suffix = "?source=cart#total";
    await page.goto("/" + locale + suffix);
    await expect(original).toBeVisible();
    await expect(page.locator("table").first()).toBeVisible();

    let release!: () => void;
    const gate = new Promise<void>(resolve => { release = resolve; });
    let requests = 0;
    await page.route("**/assets/hero-*.js", async route => {
      requests++;
      await gate;
      if (outcome === "failure") await route.abort();
      else await route.continue();
    });
    try {
      await page.locator("header select").selectOption(other);
      await page.waitForURL("/" + other + suffix);
      await expect.poll(() => requests).toBe(1);
      await expect(original).toBeVisible();
      await expect(language).toHaveAttribute("lang", locale);
      if (outcome === "back") await page.goBack();
    } finally {
      release();
    }

    const expected = outcome === "success" ? other : locale;
    await page.waitForURL("/" + expected + suffix);
    await page.waitForLoadState("networkidle");
    await expect(language).toHaveAttribute("lang", expected);
    await expect(outcome === "success" ? translated : original).toBeVisible();
    expect(requests).toBe(1);
    expect(errors).toEqual([]);
  });
}
