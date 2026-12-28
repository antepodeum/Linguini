import { expect, test, type Page } from "@playwright/test";

function observe(page: Page) {
  const catalogs: string[] = [];
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("request", request => {
    const match = new URL(request.url()).pathname.match(/\/assets\/([a-z_]+)-[^/]+\.js$/);
    if (match && !["index", "bindings", "shared"].includes(match[1])) catalogs.push(match[1]);
  });
  return { catalogs, errors, title: page.locator("h1").first() };
}

test("a direct visit and a language switch load only the active page catalog", async ({ page }, { project }) => {
  const locale = project.name;
  const other = locale === "en" ? "fr" : "en";
  const contact = async (code: string) => (await import("./generated/locales/" + code + ".js")).contact;
  const { catalogs, errors, title } = observe(page);
  await page.goto("/" + locale + "/contact?ref=one#form");
  await expect(title).toHaveText((await contact(locale)).contact_header_title);
  expect(catalogs).toEqual(["contact"]);
  await page.locator("select").first().selectOption(other);
  await expect(title).toHaveText((await contact(other)).contact_header_title);
  await expect(page.locator("html")).toHaveAttribute("lang", other);
  const url = new URL(page.url());
  expect(url.pathname + url.search + url.hash).toBe("/" + other + "/contact?ref=one#form");
  await page.goBack();
  await expect(title).toHaveText((await contact(locale)).contact_header_title);
  expect(catalogs).toEqual(["contact", "contact"]);
  expect(errors).toEqual([]);
});

test("the outgoing page retains its catalog across overlapping route loads", async ({ page }, { project }) => {
  const locale = project.name;
  const { pricing, blog, faq } = await import("./generated/locales/" + locale + ".js");
  const { catalogs, errors, title } = observe(page);
  const visit = (path: string) => page.evaluate(url => {
    const link = document.createElement("a");
    link.href = url;
    document.body.append(link);
    link.click();
    link.remove();
  }, "/" + locale + "/" + path);

  await page.goto("/");
  await expect(title).toBeVisible();
  await visit("pricing");
  await expect(title).toHaveText(pricing.pricing_header_title);
  const gate = Promise.withResolvers<void>();
  const blocked = page.waitForRequest("**/assets/faq-*.js");
  await page.route("**/assets/faq-*.js", async route => {
    await gate.promise;
    await route.continue();
  });
  try {
    await visit("faq");
    await blocked;
    await expect(title).toHaveText(pricing.pricing_header_title);
    await visit("blog");
    await expect(title).toHaveText(blog.blog_header_title);
  } finally {
    gate.resolve();
  }
  await visit("faq");
  await expect(title).toHaveText(faq.faq_header_title);
  await page.goBack();
  await expect(title).toHaveText(blog.blog_header_title);
  expect(errors).toEqual([]);
  expect(catalogs).toEqual(["home", "pricing", "faq", "blog"]);
});
