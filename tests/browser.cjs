// Run with a local installation of Playwright. Supply an optional public URL to check a deployment.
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
  const file = path.join(
    root,
    url.pathname === "/" ? "index.html" : url.pathname,
  );
  if (
    !file.startsWith(root + path.sep) ||
    !fs.existsSync(file) ||
    !fs.statSync(file).isFile()
  ) {
    res.writeHead(404);
    return res.end();
  }
  res.setHeader(
    "Content-Type",
    types[path.extname(file)] || "application/octet-stream",
  );
  fs.createReadStream(file).pipe(res);
});
async function verify(engine, url) {
  const browser = await engine.launch({ headless: true });
  try {
    const ctx = await browser.newContext({
      viewport: { width: 1366, height: 880 },
      acceptDownloads: true,
    });
    const page = await ctx.newPage();
    page.setDefaultTimeout(9000);
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    page.on("console", (m) => {
      if (m.type() === "error") errors.push(m.text());
    });
    const loc = (css) => page.locator(css);
    const click = (css) => loc(css).first().click();
    await page.goto(url, { waitUntil: "load" });
    await loc(".story").first().waitFor();
    await page.evaluate(() => document.fonts.ready);
    const count = Number(await loc("#total").innerText());
    assert.ok(count >= 1);
    const manifest = await (
      await page.request.get(new URL("data/manifest.json", url).href)
    ).json();
    assert.equal(count, manifest.count);
    assert.ok(
      (await loc("#period").innerText()).includes(
        manifest.end_exclusive.slice(11, 19),
      ),
    );
    const hours = Math.min(
      24,
      Math.ceil(
        (Date.parse(manifest.end_exclusive) - Date.parse(manifest.start)) /
          3600000,
      ),
    );
    assert.equal(await loc("[data-hour]").count(), hours);
    const latestHour = Number(
      (await loc(".story time").first().innerText()).slice(0, 2),
    );
    assert.equal(await loc("#failure").isVisible(), false);
    assert.equal(await loc(".pick").count(), 3);
    await click("#nextPicks");
    assert.equal(await loc(".pick").count(), 12);
    assert.equal(await loc('.pick a[href^="https://"]').count(), 24);
    await click("#nextPicks");
    await click(".world summary");
    await click('[data-clock="7"]');
    assert.equal(await loc(".newYear").count(), 2);
    assert.match(await loc("#vnClock").innerText(), /00:00/);
    await click('[data-clock="25"]');
    assert.equal(await loc(".newYear").count(), 4);
    await click(".world summary");
    for (const width of [320, 375, 390, 620, 768, 801, 1024, 1190, 1440]) {
      await page.setViewportSize({ width, height: 860 });
      assert.equal(
        await page.evaluate(() => document.documentElement.scrollWidth),
        width,
        "Overflow " + width,
      );
    }
    const number = async () => parseInt(await loc("#summary").innerText(), 10);
    assert.equal(await number(), count);
    await click("#more");
    assert.equal(await loc(".story").count(), Math.min(30, count));
    await loc("#q").fill("truc thang");
    assert.ok((await number()) >= 2);
    await loc("#q").fill("khongtimthaybatkythuGiXYZ");
    assert.equal(await loc(".empty").count(), 1);
    assert.ok(await loc("#csv").isDisabled());
    await click("#clear");
    await loc("#source").selectOption("NASA");
    const n = await number();
    assert.ok(n > 0);
    assert.equal(await loc(".story").count(), n);
    await loc("#lang").selectOption("vi");
    assert.equal(await number(), 0);
    await loc("#lang").selectOption("en");
    assert.equal(await number(), n);
    const [download] = await Promise.all([
      page.waitForEvent("download"),
      click("#csv"),
    ]);
    const data = fs.readFileSync(await download.path(), "utf8");
    assert.equal(data.split("\r\n").length, n + 1);
    assert.ok(data.includes("NASA"));
    assert.ok(!data.includes("VnExpress"));
    await click("#clear");
    await click('[data-topic="Du lịch"]');
    assert.ok((await number()) > 0);
    await click("#clear");
    await click('[data-hour="0"]');
    assert.ok((await number()) > 0);
    assert.ok(
      (await loc(".story time").allInnerTexts()).every((t) =>
        t.startsWith("00:"),
      ),
    );
    await click("#clear");
    await loc("#order").selectOption("oldest");
    assert.equal(await loc(".story time").first().innerText(), "00:00");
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
    const share = new URL(url);
    share.searchParams.set("source", "NASA");
    share.searchParams.set("lang", "en");
    share.hash = "dong-tin";
    await page.goto(share.href);
    await loc(".story").first().waitFor();
    assert.equal(await number(), n);
    const hourly = new URL(url);
    hourly.searchParams.set("hour", String(latestHour));
    await page.goto(hourly.href);
    await loc(".story").first().waitFor();
    assert.equal(
      await loc('[data-hour="' + latestHour + '"]').getAttribute(
        "aria-pressed",
      ),
      "true",
    );
    assert.ok(
      (await loc(".story time").allInnerTexts()).every(
        (t) => Number(t.slice(0, 2)) === latestHour,
      ),
    );
    assert.deepEqual(errors, []);
    console.log(
      engine.name(),
      count,
      "articles, 9 viewports, filters, clock, CSV, bookmarks, deep links OK",
    );
  } finally {
    await browser.close();
  }
}
(async () => {
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  try {
    const url =
      process.argv[2] || "http://127.0.0.1:" + server.address().port + "/";
    for (const engine of process.env.QUICK
      ? [chromium]
      : [chromium, firefox, webkit])
      await verify(engine, url);
  } finally {
    server.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
