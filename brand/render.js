// Renders the poster (PNG + PDF) and the social card (PNG) with the pre-installed Playwright.
// Usage: node render.js   (called by build.py)
const { chromium } = require("playwright");
const path = require("path");
const here = (p) => "file://" + path.join(__dirname, p);
(async () => {
  const browser = await chromium.launch();
  const poster = await browser.newPage({ viewport: { width: 1587, height: 2245 }, deviceScaleFactor: 1.5 });
  await poster.goto(here("poster/poster-a2.html"), { waitUntil: "networkidle" });
  await poster.evaluate(() => document.fonts.ready);
  await poster.screenshot({ path: path.join(__dirname, "../apps/web/site/assets/poster-a2.png") });
  await poster.pdf({ path: path.join(__dirname, "../apps/web/site/assets/poster-a2.pdf"), width: "420mm", height: "594mm", printBackground: true, pageRanges: "1" });
  const og = await browser.newPage({ viewport: { width: 1200, height: 630 } });
  await og.goto(here("poster/og-image.html"), { waitUntil: "networkidle" });
  await og.evaluate(() => document.fonts.ready);
  await og.screenshot({ path: path.join(__dirname, "../apps/web/site/assets/og-image.png") });
  await browser.close();
})().catch((e) => { console.error(e); process.exit(1); });
