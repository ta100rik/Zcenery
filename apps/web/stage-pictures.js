// Makes the still pictures of the home page's 3D stage: a realistic one of each scene (site/assets/stage/photo-*.webp),
// for wide and for narrow windows, and the one above the text pages (site/assets/stage-wide.jpg). Run it after changing site/stage/:
//   (cd apps/web/site && python3 -m http.server 8080) & node apps/web/stage-pictures.js
const { chromium } = require('playwright');
const fs = require('node:fs');
const path = require('node:path');

const SITE = process.env.SITE || 'http://localhost:8080/';
const ASSETS = path.join(__dirname, 'site/assets');
const AT_ONCE = 3;   // more would only wait for each other

const FIXED = [
  { file: 'stage-wide.jpg', width: 1600, height: 900, chapter: 0, look: 'sunset', textRoom: { beside: 0, under: 0 } },
];

async function photos() {
  const { PHOTOS, photoOf } = await import('./site/stage/looks.mjs');
  const shapes = [{ narrow: false, width: 2160, height: 1080 }, { narrow: true, width: 1260, height: 1401 }];
  return PHOTOS.flatMap((looks, chapter) => looks.flatMap((look) => shapes.map(({ narrow, ...size }) => (
    { file: `stage/${photoOf(chapter, look, narrow)}`, ...size, chapter, look }))));
}

// Runs in the page. Answers the picture as a data URL.
async function drawStage({ textRoom, chapter, look, type }) {
  document.body.innerHTML = '<canvas style="position:fixed;inset:0;width:100vw;height:100vh"></canvas>';
  const canvas = document.querySelector('canvas');
  const { Stage } = await import('/stage/stage.mjs');
  const { GROUPS, LOOKS, cameraAt } = await import('/stage/looks.mjs');
  const stage = new Stage(canvas, { calm: true, best: true, textRoom });
  GROUPS.forEach((name) => stage.setGroup(name, LOOKS[look][name]));
  stage.setCamera(cameraAt(chapter));
  await stage.ready;
  stage.tick(performance.now());
  return canvas.toDataURL(type, 0.76);
}

async function takePicture(browser, { file, width, height, ...scene }) {
  const page = await browser.newPage({ viewport: { width, height } });
  await page.goto(`${SITE}legal/licences.html`);
  await page.addScriptTag({ url: `${SITE}assets/vendor/three.min.js` });
  await page.addScriptTag({ url: `${SITE}assets/vendor/GLTFLoader.min.js` });
  const picture = await page.evaluate(drawStage, { ...scene, type: file.endsWith('.webp') ? 'image/webp' : 'image/jpeg' });
  fs.writeFileSync(path.join(ASSETS, file), Buffer.from(picture.split(',')[1], 'base64'));
  await page.close();
}

(async () => {
  const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
  const waiting = [...FIXED, ...await photos()].filter(({ file }) => file.includes(process.argv[2] || ''));
  const work = async () => { while (waiting.length) await takePicture(browser, waiting.shift()); };
  await Promise.all(Array.from({ length: AT_ONCE }, work));
  await browser.close();
})();
