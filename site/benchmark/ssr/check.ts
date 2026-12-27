import { expect, test } from "@playwright/test";
import pkg from "./package.json" with { type: "json" };

// Compare the text of the whole page, including layout and nested components.
// Ignore framework boot scripts and normalize whitespace around component boundaries.
function pageText(html?: string) {
  const doc = html ? new DOMParser().parseFromString(html, "text/html") : document;
  const body = doc.body.cloneNode(true) as HTMLElement;
  body.querySelectorAll("script, style, noscript, svg").forEach(node => node.remove());
  const walker = document.createTreeWalker(body, NodeFilter.SHOW_TEXT);
  const parts: string[] = [];
  while (walker.nextNode()) {
    const text = walker.currentNode.textContent?.replace(/\s+/g, " ").trim();
    if (text) parts.push(text);
  }
  return parts.join(" ");
}

// Keep route and hydration assertions outside the timed probes.
test("the server HTML survives hydration and locale navigation", async ({ page, request }, { project }) => {
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", event => {
    if (/hydration.*mismatch/i.test(event.text())) errors.push(event.text());
  });
  const payloads: string[] = [];
  page.on("request", req => {
    if (req.url().includes("/assets/linguini/")) payloads.push(req.url());
  });
  await page.addInitScript(() => {
    new MutationObserver((_, observer) => {
      const title = document.querySelector("h1");
      if (title) {
        Object.assign(window, { originalTitle: title });
        observer.disconnect();
      }
    }).observe(document, { subtree: true, childList: true });
  });
  const current = project.name;
  const target = current === "en" ? "fr" : "en";
  const content = async (html: string, locale: string) => {
    const result = await page.evaluate(text => {
      const doc = new DOMParser().parseFromString(text, "text/html");
      return {
        lang: doc.documentElement.lang,
        title: doc.querySelector("h1")?.textContent?.trim(),
        description: doc.querySelector("h1 + p")?.textContent?.trim(),
      };
    }, html);
    expect(result.lang).toBe(locale);
    expect(result.title).toBeTruthy();
    return result;
  };
  for (const slug of PAGES) {
    const path = slug === "home" ? "" : "/" + slug;
    payloads.length = 0;
    const response = await page.goto("/" + current + path);
    expect(response?.status()).toBe(200);
    const html = await response!.text();
    const initial = await content(html, current);
    const title = page.locator("h1").first();
    await page.waitForFunction(() => performance.getEntriesByName("hydration_duration").length > 0);
    await expect(title).toHaveText(initial.title!);
    expect(await page.evaluate(pageText)).toBe(await page.evaluate(pageText, html));
    expect(await title.evaluate(node => node === Reflect.get(window, "originalTitle"))).toBe(true);
    if (pkg.name === "sveltekit-linguini") {
      expect(payloads).toHaveLength(1);
      expect(payloads[0]).toContain("/" + current + ".js");
    }

    const next = "/" + target + path;
    const other = await request.get(next);
    expect(other.status()).toBe(200);
    const destination = await content(await other.text(), target);
    await page.locator("header select").first().selectOption(target);
    await expect(page).toHaveURL(next);
    await expect(page.locator("html")).toHaveAttribute("lang", target);
    await expect(title).toHaveText(destination.title!);
    if (destination.description) {
      await expect(page.locator("h1 + p").first()).toHaveText(destination.description);
    }
    expect(errors).toEqual([]);
  }
});
