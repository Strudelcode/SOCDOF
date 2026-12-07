/**
 * Captures the sign-in hand-over at a forced 1440 x 900 CSS viewport and device pixel ratio 2.
 *
 * The preview panel of the desktop app reports whatever scale the window's monitor has, so the
 * measurement of the sign-in frame cannot rely on it. This harness launches its own Chromium through
 * Playwright and pins the metrics with `Emulation.setDeviceMetricsOverride` (the same call
 * `desktop-capture.mjs` uses), so `window.devicePixelRatio` is exactly 2 and `window.socdofView`
 * has to report 1440 x 900 points over a 2880 x 1800 canvas.
 *
 * It seeds a database image into IndexedDB (the app has no auto login in that image), signs in with
 * real mouse and keyboard events and samples the parity export of every painted frame. That shows
 * whether the frame that finishes the sign-in is the desktop or one more render of the cleared form.
 *
 * Usage: node scripts/gui-parity/login-transition-capture.mjs [database.sqlite]
 */

import fs from 'node:fs';

import { chromium } from 'playwright';

const URL = 'http://127.0.0.1:3001/rust/';
const DATABASE = process.argv[2] || 'target/dumped-checkhash.sqlite';
const PASSWORD = 'Socdof2026!';
const SCREENSHOT = 'docs/artifacts/gui-parity/r90-1440x900-dpr2-login-to-desktop.png';
const STORAGE_KEYS = [
  'sqlite',
  'folder:/Portable/SOCDOF-Daten',
  'folder:/Portable/SOCDOF',
  'folder:/SOCDOF',
];

/** Writes the database image under every storage key, so the pointer cannot pick a stale one. */
async function seedDatabase(page, base64) {
  await page.evaluate(
    async ({ image, keys }) => {
      const bytes = Uint8Array.from(atob(image), (char) => char.charCodeAt(0));
      const database = await new Promise((resolve, reject) => {
        const request = indexedDB.open('socdof');
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
      });
      await new Promise((resolve, reject) => {
        const transaction = database.transaction('app', 'readwrite');
        const store = transaction.objectStore('app');
        for (const key of keys) {
          store.put(bytes, key);
        }
        transaction.oncomplete = resolve;
        transaction.onerror = () => reject(transaction.error);
      });
      database.close();
    },
    { image: base64, keys: STORAGE_KEYS },
  );
}

/**
 * Samples the parity export of the last painted frame on every animation frame.
 *
 * A gate screen registers no region while the loading screen runs and one `auth-window` region for
 * the form; the desktop registers tiles and the taskbar. The sample list therefore shows exactly
 * which frame carried the finish of the sign-in.
 */
async function startFrameLog(page) {
  await page.evaluate(() => {
    const bootstrap = [...document.querySelectorAll('script[type=module]')]
      .map((script) => script.textContent || '')
      .find((text) => text.includes('import init'));
    const specifier = bootstrap && bootstrap.match(/from\s*'([^']+)'/);
    if (!specifier) {
      throw new Error('the wasm bootstrap module could not be resolved');
    }
    const loader = import(specifier[1]);
    window.__frames = [];
    window.__sampling = true;
    const sample = async () => {
      if (!window.__sampling) {
        return;
      }
      try {
        const snapshot = JSON.parse((await loader).socdof_parity());
        const signedIn = Boolean(snapshot.state && snapshot.state.signedIn);
        const kinds = [...new Set(snapshot.regions.map((region) => region.kind))];
        const kind = signedIn ? 'desktop' : kinds.length === 0 ? 'gate-empty' : kinds.join('+');
        window.__frames.push({
          at: Math.round(performance.now()),
          kind,
          signedIn,
          regions: snapshot.regions.length,
        });
      } catch (error) {
        window.__frames.push({ at: Math.round(performance.now()), kind: `error:${error}` });
      }
      requestAnimationFrame(sample);
    };
    requestAnimationFrame(sample);
  });
}

/** Reads a page-level value without waiting on the next frame. */
async function view(page) {
  return page.evaluate(() => ({
    dpr: window.devicePixelRatio,
    view: JSON.parse(window.socdofView || 'null'),
    inner: [window.innerWidth, window.innerHeight],
  }));
}

async function main() {
  const base64 = fs.readFileSync(DATABASE).toString('base64');
  // The bundled browser build can lag behind the installed Playwright version, so the harness runs
  // the installed Chrome instead of downloading another Chromium.
  const browser = await chromium.launch({ channel: process.env.SOCDOF_BROWSER_CHANNEL || 'chrome' });
  const context = await browser.newContext({
    viewport: { width: 1440, height: 900 },
    deviceScaleFactor: 2,
  });

  // 1. Boot once so the app creates the `socdof` schema, then close it again. A running edition
  //    writes its own image back on every debounced persist, so the seed has to come from a page
  //    that does not run the app.
  const bootstrap = await context.newPage();
  await bootstrap.goto(URL, { waitUntil: 'load' });
  await bootstrap.waitForFunction(() => Boolean(window.socdofView), null, { timeout: 30000 });
  await bootstrap.close();

  // 2. Seed the database image from the reference page (same origin, its own database).
  const seeder = await context.newPage();
  await seeder.goto('http://127.0.0.1:3001/', { waitUntil: 'domcontentloaded' }).catch(() => {});
  await seedDatabase(seeder, base64);
  await seeder.close();

  // 3. A fresh page boots straight from the seeded image into the sign-in card.
  const page = await context.newPage();
  const cdp = await context.newCDPSession(page);
  await cdp.send('Emulation.setDeviceMetricsOverride', {
    width: 1440,
    height: 900,
    deviceScaleFactor: 2,
    mobile: false,
    screenWidth: 1440,
    screenHeight: 900,
  });
  await page.goto(URL, { waitUntil: 'load' });
  await page.waitForFunction(() => Boolean(window.socdofView), null, { timeout: 30000 });

  const loaded = await view(page);
  if (loaded.dpr !== 2) {
    throw new Error(`device pixel ratio is ${loaded.dpr}, not 2`);
  }

  await startFrameLog(page);
  await page.waitForTimeout(800);

  // Real pointer and keyboard input on the sign-in card: focus the password field and type.
  await page.mouse.click(720, 664);
  await page.waitForTimeout(500);
  await page.keyboard.type(PASSWORD, { delay: 40 });
  await page.waitForTimeout(400);

  const submittedAt = await page.evaluate(() => window.__frames.length);
  await page.keyboard.press('Enter');

  await page.waitForFunction(
    () => window.__frames.some((frame) => frame.kind === 'desktop'),
    null,
    { timeout: 20000 },
  );
  const afterLogin = await view(page);
  await page.screenshot({ path: SCREENSHOT });

  const frames = await page.evaluate(() => {
    window.__sampling = false;
    return window.__frames;
  });
  const regions = await page.evaluate(async () => {
    const bootstrap = [...document.querySelectorAll('script[type=module]')]
      .map((script) => script.textContent || '')
      .find((text) => text.includes('import init'));
    const specifier = bootstrap.match(/from\s*'([^']+)'/)[1];
    const snapshot = JSON.parse((await import(specifier)).socdof_parity());
    return {
      signedIn: Boolean(snapshot.state && snapshot.state.signedIn),
      regions: snapshot.regions.length,
      tiles: snapshot.regions
        .filter((region) => region.kind === 'tile')
        .map((region) => [region.id, region.rect.map(Math.round)]),
      taskbar: snapshot.regions
        .filter((region) => region.kind === 'taskbar')
        .map((region) => [region.id, region.rect.map(Math.round)]),
    };
  });

  const afterSubmit = frames.slice(submittedAt);
  const lastLoading = afterSubmit.map((frame) => frame.kind).lastIndexOf('gate-empty');
  const tail = lastLoading >= 0 ? afterSubmit.slice(lastLoading) : afterSubmit;
  const desktopFramesBeforeFinish = afterSubmit.filter((frame) => frame.kind === 'desktop').length;

  const summary = {
    screenshot: SCREENSHOT,
    database: DATABASE,
    start: loaded,
    afterLogin,
    framesAfterSubmit: afterSubmit.map((frame) => frame.kind),
    formFramesAfterLoading: tail.filter((frame) => frame.kind.includes('auth-window')).length,
    desktopFrames: desktopFramesBeforeFinish,
    framesUntilDesktop: tail.findIndex((frame) => frame.kind === 'desktop'),
    desktop: regions,
  };
  fs.writeFileSync('target/login-transition-summary.json', JSON.stringify(summary, null, 2));
  console.log(JSON.stringify({ ...summary, desktop: { ...regions, tiles: regions.tiles.length } }, null, 2));

  await browser.close();

  if (summary.afterLogin.dpr !== 2) {
    throw new Error('the device pixel ratio changed during the run');
  }
  if (summary.afterLogin.view.canvas[0] !== 2880 || summary.afterLogin.view.canvas[1] !== 1800) {
    throw new Error(`canvas is ${summary.afterLogin.view.canvas}, expected 2880x1800`);
  }
  if (summary.formFramesAfterLoading !== 0) {
    throw new Error('the cleared sign-in form was painted again after the loading screen');
  }
  if (summary.framesUntilDesktop !== 1) {
    throw new Error(`the desktop arrived after ${summary.framesUntilDesktop} frames past the loading screen`);
  }
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
