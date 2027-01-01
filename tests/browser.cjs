// Run against the local archive or pass a deployed base URL. QUICK=1 uses Chromium only.
const { chromium, firefox, webkit } = require("playwright-core");
const fs = require("node:fs");
const path = require("node:path");
const http = require("node:http");
const assert = require("node:assert/strict");
const root = path.resolve(__dirname, "../docs");
const types = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".svg": "image/svg+xml",
  ".json": "application/json",
  ".jsonl": "application/jsonl",
  ".woff2": "font/woff2",
};
const server = http.createServer((req, res) => {
  const url = new URL(req.url, "http://localhost/");
  const file = path.join(root, url.pathname === "/" ? "index.html" : url.pathname);
  if (!file.startsWith(root + path.sep) || !fs.existsSync(file) || !fs.statSync(file).isFile()) {
    res.writeHead(404);
    return res.end();
  }
  res.setHeader("Content-Type", types[path.extname(file)] || "application/octet-stream");
  fs.createReadStream(file).pipe(res);
});
const label = (date) => date.split("-").reverse().join("/");
async function verify(engine, base) {
  const browser = await engine.launch({ headless: true });
  try {
    const ctx = await browser.newContext({
      viewport: { width: 1366, height: 880 }, acceptDownloads: true,
    });
    await ctx.addInitScript(() => {
      Object.defineProperty(navigator, "clipboard", {
        configurable: true, value: { writeText: async (text) => { window.sharedUrl = text; } },
      });
    });
    const page = await ctx.newPage();
    page.setDefaultTimeout(12000);
    const errors = [];
    let expectedFailure = false;
    page.on("pageerror", (error) => errors.push(error.message));
    page.on("console", (message) => {
      if (message.type() === "error" && !expectedFailure)
        errors.push(message.text());
    });
    const catalog = await (await page.request.get(new URL("editions.json", base).href)).json();
    assert.ok(catalog.editions.length >= 3);
    const loc = (css) => page.locator(css);
    const click = (css) => loc(css).first().click();
    const number = async () => parseInt(await loc("#summary").innerText(), 10);
    const dated = (date) => {
      const url = new URL(base);
      url.search = "";
      url.searchParams.set("date", date);
      url.hash = "";
      return url;
    };
    // The unqualified URL selects the catalog's latest edition.
    const landing = new URL(base);
    landing.search = landing.hash = "";
    await page.goto(landing.href);
    await loc(".story").first().waitFor();
    assert.equal(await loc("#editionDate").inputValue(), catalog.latest);
    for (const edition of catalog.editions) {
      const url = dated(edition.date);
      const manifest = await (await page.request.get(new URL(edition.path + "/manifest.json", base).href)).json();
      const body = await (await page.request.get(new URL(edition.path + "/news.jsonl", base).href)).text();
      const rows = body.trim().split("\n").map((line) => JSON.parse(line));
      const count = manifest.count;
      await page.goto(url.href);
      await loc(".story").first().waitFor();
      await page.evaluate(() => document.fonts.ready);
      assert.equal(Number(await loc("#total").innerText()), count);
      assert.equal(await loc("#editionDate").inputValue(), edition.date);
      assert.equal(await loc("#failure").isVisible(), false);
      assert.ok((await page.title()).includes(label(edition.date)));
      assert.ok((await loc("#coverage").innerText()).includes(label(edition.date)));
      assert.ok((await loc("#period").innerText()).includes(manifest.end_exclusive.slice(11, 19)));
      assert.ok((await loc("#manifestLink").getAttribute("href")).endsWith(edition.path + "/manifest.json"));
      assert.equal(await loc("#jsonDownload").getAttribute("download"),
        "nhip-sang-" + edition.date.replaceAll("-", "") + ".jsonl");
      assert.equal(await loc("[data-hour]").count(), Math.min(24,
        Math.ceil((Date.parse(manifest.end_exclusive) - Date.parse(manifest.start)) / 3600000)));
      assert.equal(await loc(".pick").count(), Math.min(3, count));
      if (count > 3) {
        await click("#nextPicks");
        assert.equal(await loc(".pick").count(), Math.min(12, count));
        await click("#nextPicks");
      }
      if (edition.date === "2026-12-31") {
        assert.equal(await loc("#worldClock").isVisible(), true);
        assert.match(await loc("h1").innerText(), /5\s+giờ chiều/);
        await click(".world summary");
        await click('[data-clock="7"]');
        assert.equal(await loc(".newYear").count(), 2);
        assert.match(await loc("#vnClock").innerText(), /00:00/);
        await click('[data-clock="25"]');
        assert.equal(await loc(".newYear").count(), 4);
        await click(".world summary");
      } else {
        assert.equal(await loc("#worldClock").isVisible(), false);
        assert.equal(await loc("h1").innerText(), rows[0].title);
        assert.equal(await loc("#heroLink").getAttribute("href"), rows[0].url);
        assert.equal(await loc(".pick p").count(), 0);
      }
      for (const width of [320, 375, 390, 620, 768, 801, 1024, 1190, 1440]) {
        await page.setViewportSize({ width, height: 860 });
        assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width,
          edition.date + " overflow at " + width);
      }
      assert.equal(await number(), count);
      if (count > 15) {
        await click("#more");
        assert.equal(await loc(".story").count(), Math.min(30, count));
      }
      await loc("#q").fill(rows[0].title);
      assert.ok((await number()) >= 1);
      await loc("#q").fill("khongtimthaybatkythuGiXYZ");
      assert.equal(await loc(".empty").count(), 1);
      assert.ok(await loc("#csv").isDisabled());
      await click("#clear");
      const selected = rows[0];
      const selectedRows = rows.filter((row) => row.source === selected.source && row.lang === selected.lang);
      await loc("#source").selectOption(selected.source);
      await loc("#lang").selectOption(selected.lang);
      assert.equal(await number(), selectedRows.length);
      const [download] = await Promise.all([page.waitForEvent("download"), click("#csv")]);
      const csv = fs.readFileSync(await download.path(), "utf8");
      assert.equal(csv.split("\r\n").length, selectedRows.length + 1);
      assert.ok(csv.includes(selected.source));
      assert.equal(download.suggestedFilename(),
        "nhip-sang-" + edition.date.replaceAll("-", "") + "-" + selectedRows.length + ".csv");
      await click("#share");
      await page.waitForFunction(() => window.sharedUrl);
      const shared = new URL(await page.evaluate(() => window.sharedUrl));
      assert.equal(shared.searchParams.get("date"), edition.date);
      assert.equal(shared.searchParams.get("source"), selected.source);
      assert.equal(shared.searchParams.get("lang"), selected.lang);
      await page.goto(shared.href);
      await loc(".story").first().waitFor();
      assert.equal(await number(), selectedRows.length);
      await click("#clear");
      const hour = selected.published.slice(11, 13);
      await click('[data-hour="' + Number(hour) + '"]');
      assert.equal(await number(), rows.filter((row) => row.published.slice(11, 13) === hour).length);
      assert.ok((await loc(".story time").allInnerTexts()).every((time) => time.startsWith(hour + ":")));
      await click("#clear");
      await loc("#order").selectOption("oldest");
      assert.equal(await loc(".story time").first().getAttribute("datetime"), rows.at(-1).published);
      await click("#clear");
      await click("#heroSave button");
      assert.equal(await loc("#nSaved").innerText(), "1");
      await page.reload();
      await loc(".story").first().waitFor();
      await click("#saved");
      assert.equal(await number(), 1);
      await click(".story .save");
      assert.equal(await number(), 0);
      await click("#clear");
      console.log(engine.name(), edition.date, count, "articles: dates, 9 widths, filters, CSV, bookmarks, sharing OK");
    }
    const other = catalog.editions.find((edition) => edition.date !== catalog.latest);
    await loc("#editionDate").selectOption(other.date);
    await page.waitForURL((url) => url.searchParams.get("date") === other.date);
    await loc(".story").first().waitFor();
    assert.equal(await loc("#editionDate").inputValue(), other.date);
    // A mixed deployment must fail visibly rather than show an unverified snapshot.
    const latest = catalog.editions.find((edition) => edition.date === catalog.latest);
    const jsonPattern = "**/" + latest.path + "/news.jsonl";
    await page.route(jsonPattern, async (route) => {
      const response = await route.fetch();
      await route.fulfill({ response, body: (await response.text()) + " " });
    });
    expectedFailure = true;
    await page.goto(dated(latest.date).href);
    await loc("#failure").waitFor({ state: "visible" });
    assert.equal(await loc(".story").count(), 0);
    assert.equal(await loc("#hero").isVisible(), false);
    await page.unroute(jsonPattern);
    expectedFailure = false;
    await click("#retry");
    await loc(".story").first().waitFor();
    assert.equal(await loc("#failure").isVisible(), false);
    expectedFailure = true;
    await page.goto(dated("2099-01-01").href);
    await loc("#failure").waitFor({ state: "visible" });
    assert.equal(await loc(".story").count(), 0);
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
}
(async () => {
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  try {
    const url = process.argv[2] || "http://127.0.0.1:" + server.address().port + "/";
    for (const engine of process.env.QUICK ? [chromium] : [chromium, firefox, webkit])
      await verify(engine, url);
  } finally {
    server.close();
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
