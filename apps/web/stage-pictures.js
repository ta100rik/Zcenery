// Makes the still pictures of the home page's 3D stage (site/assets/stage-*.jpg): what visitors see before
// the 3D stage has loaded, and the picture above the text pages. Run it after changing site/stage/:
//   (cd apps/web/site && python3 -m http.server 8080) & node apps/web/stage-pictures.js
const { chromium } = require('playwright');
const path = require('node:path');

const SITE = process.env.SITE || 'http://localhost:8080/';
const ASSETS = path.join(__dirname, 'site/assets');
const PICTURES = [
  { file: 'stage-home.jpg', width: 1600, height: 900 },
  { file: 'stage-phone.jpg', width: 640, height: 1280 },
  { file: 'stage-wide.jpg', width: 1600, height: 900, textRoom: { beside: 0, under: 0 } },
];

async function drawStage({ textRoom }) {
  document.body.innerHTML = '<canvas style="position:fixed;inset:0;width:100vw;height:100vh"></canvas>';
  const { Stage } = await import('/stage/stage.mjs');
  const { GROUPS, LOOKS, cameraAt } = await import('/stage/looks.mjs');
  const stage = new Stage(document.querySelector('canvas'), { calm: true, textRoom });
  GROUPS.forEach((name) => stage.setGroup(name, LOOKS.sunset[name]));
  stage.setCamera(cameraAt(0));
}

async function takePicture(browser, { file, width, height, textRoom }) {
  const page = await browser.newPage({ viewport: { width, height } });
  await page.goto(`${SITE}legal/licences.html`);
  await page.addScriptTag({ url: `${SITE}assets/vendor/three.min.js` });
  await page.evaluate(drawStage, { textRoom });
  await page.waitForTimeout(1500);
  await page.screenshot({ path: path.join(ASSETS, file), type: 'jpeg', quality: 72 });
}

(async () => {
  const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
  await Promise.all(PICTURES.map((picture) => takePicture(browser, picture)));
  await browser.close();
})();
