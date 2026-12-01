/**
 * Desktop capture harness: brings the TypeScript reference (`/`) and the Rust edition (`/rust/`)
 * into the same state at the same viewport, theme and wall-clock time, and writes the screenshots
 * the parity measurement compares.
 *
 * Both editions read the clock from `Date.now()` every frame, so `page.clock.setFixedTime` pins the
 * rendered time to the same second instead of racing two screenshots. Device pixel ratio is 2, which
 * is what the previous rounds measured (896 x 961 CSS -> 1792 x 1922 pixels).
 *
 * The appearance comes from stored state instead of a tray click: the reference reads
 * `socdof_theme_mode` from localStorage, the edition reads `theme_mode` from its seeded database
 * (`socdof-ui-seed-sheet --theme <light|dark>`), so neither capture depends on hit coordinates.
 *
 * Usage from a Playwright script:
 *
 *   import { chromium } from 'playwright';
 *   import { captureReference, captureEdition, VIEWPORTS } from './desktop-capture.mjs';
 *
 *   const browser = await chromium.launch();
 *   const page = await browser.newPage();
 *   for (const view of VIEWPORTS) {
 *     await captureReference(page, { url: 'http://127.0.0.1:3001/', ...view, theme: 'light',
 *                                    path: `assets/ts-${view.name}-light.png` });
 *     await captureEdition(page, { url: 'http://127.0.0.1:3001/rust/', ...view, theme: 'light',
 *                                  snapshot: `target/seed-light.snapshot`,
 *                                  path: `assets/rust-${view.name}-light.png` });
 *   }
 */

import fs from 'node:fs';

import { seedDesktop } from './seed-desktop.js';

/** Wall clock every capture is pinned to (`Date.now()` in both editions). */
export const CLOCK_ISO = '2026-11-30T02:52:33';

/** Viewports the parity matrix covers, all at device pixel ratio 2. */
export const VIEWPORTS = [
  { name: '1280x800', width: 1280, height: 800 },
  { name: '1440x900', width: 1440, height: 900 },
  { name: '896x961', width: 896, height: 961 },
];

/** Sets the CSS viewport and the 2x device scale of the measurement. */
export async function setViewport(page, width, height) {
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Emulation.setDeviceMetricsOverride', {
    width,
    height,
    deviceScaleFactor: 2,
    mobile: false,
    screenWidth: width,
    screenHeight: height,
  });
}

/** Pins the page clock so both editions render the same second. */
export async function freezeClock(page, iso = CLOCK_ISO) {
  await page.clock.setFixedTime(new Date(iso));
}

/** Parks the pointer on the wallpaper so no tile or button carries a hover state. */
async function parkPointer(page, width, height) {
  await page.mouse.move(width / 2, height / 2 - 60);
  await page.waitForTimeout(500);
}

/**
 * Stores the appearance of the TypeScript reference before it boots.
 *
 * `App.tsx` reads `company.theme_mode` from Dexie (`LocalOdooERP_DB` / `settings` /
 * `company_profile`) and only falls back to the `socdof_theme_mode` cache, so writing the record and
 * reloading is the same path the app's own appearance setting takes.
 */
async function storeReferenceTheme(page, theme) {
  await page.evaluate(async (value) => {
    const database = await new Promise((resolve, reject) => {
      const request = indexedDB.open('LocalOdooERP_DB');
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
    const transaction = database.transaction('settings', 'readwrite');
    const store = transaction.objectStore('settings');
    const current = store.get('company_profile');
    const record = await new Promise((resolve) => {
      current.onsuccess = () => resolve(current.result);
    });
    store.put({ key: 'company_profile', value: { ...(record?.value || {}), theme_mode: value } });
    await new Promise((resolve) => {
      transaction.oncomplete = resolve;
    });
    database.close();
    localStorage.setItem('socdof_theme_mode', value);
    if (value === 'dark') {
      localStorage.setItem('odoo_theme_dark', 'true');
    } else {
      localStorage.setItem('odoo_theme_dark', 'false');
    }
  }, theme);
}

/**
 * Password of the seeded reference administrator.
 *
 * The reference keeps no persisted session across a reload, so every capture signs in again. The
 * workspace itself is created once through the reference's own setup wizard (German, business
 * account, the twelve business apps, company "SOCDOF Demo GmbH", administrator `admin`); the Rust
 * seed carries the same records.
 */
const REFERENCE_PASSWORD = 'Socdof!2026';

/** Signs in on the reference when the lock screen is up and waits for the desktop. */
async function unlockReference(page, wait) {
  const locked = await page.evaluate(() => Boolean(document.querySelector('input[type=password]')));
  if (!locked) {
    return;
  }
  await page.evaluate((password) => {
    const input = document.querySelector('input[type=password]');
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(input, password);
    input.dispatchEvent(new Event('input', { bubbles: true }));
  }, REFERENCE_PASSWORD);
  await page.click('button[aria-label="Anmelden"]', { force: true });
  await page
    .waitForFunction(() => !document.querySelector('input[type=password]'), { timeout: 20000 })
    .catch(() => {});
  await page.waitForTimeout(wait);
}

/** Captures the desktop of the TypeScript reference. */
export async function captureReference(
  page,
  { url, width, height, theme = 'light', path, wait = 3000 },
) {
  await setViewport(page, width, height);
  await page.goto(url, { waitUntil: 'load' });
  await freezeClock(page);
  await page.waitForTimeout(wait);
  await storeReferenceTheme(page, theme);
  await page.reload({ waitUntil: 'load' });
  await freezeClock(page);
  await page.waitForTimeout(wait);
  await unlockReference(page, wait);
  const isDark = () =>
    page.evaluate(() => document.documentElement.classList.contains('dark'));
  // A running session can rewrite the stored profile while the page unloads, so the tray toggle
  // stays as a fallback and the `dark` class on `<html>` is the check that matches the pixels.
  for (let attempt = 0; attempt < 3 && (theme === 'dark') !== (await isDark()); attempt++) {
    await page
      .getByRole('button', { name: /Design wechseln|switch design|changer de th|cmbiar/i })
      .first()
      .click({ force: true });
    await page.waitForTimeout(1200);
  }
  if ((theme === 'dark') !== (await isDark())) {
    throw new Error(`reference did not switch to ${theme}`);
  }
  await freezeClock(page);
  await parkPointer(page, width, height);
  await page.screenshot({ path });
  return path;
}

/**
 * Captures the desktop of the Rust edition from a database image with the wanted theme.
 *
 * The running edition owns the IndexedDB image and writes it back when the page unloads, so the
 * capture closes the page first, seeds from a second page of the same origin and only then opens a
 * fresh page that boots straight from the seeded image.
 */
export async function captureEdition(
  page,
  { url, width, height, theme = 'light', path, snapshot, seedPage, wait = 3500 },
) {
  if (!page.isClosed()) {
    await page.close();
  }
  const seeder = seedPage && !seedPage.isClosed() ? seedPage : null;
  if (!seeder) {
    throw new Error('captureEdition needs a same-origin seedPage (the reference page)');
  }
  const image = fs.readFileSync(snapshot).toString('base64');
  await seeder.evaluate(seedDesktop, image);
  const edition = await seeder.context().newPage();
  await setViewport(edition, width, height);
  await edition.goto(url, { waitUntil: 'load' });
  await freezeClock(edition);
  await edition.waitForTimeout(wait);
  await parkPointer(edition, width, height);
  await edition.screenshot({ path });
  await edition.close();
  return path;
}
