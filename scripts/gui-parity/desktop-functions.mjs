// Functional parity of the desktop: every tile, every taskbar pin, the search pill, the language
// chip and a private account, click by click against the TypeScript reference.
//
// The reference is a DOM application, the Rust edition paints a canvas. To compare the *targets* and
// not just the pixels, the Rust build exposes `window.wasmBindings.socdof_parity()`, a JSON snapshot
// of what the last frame drew (see `crates/ui/src/parity.rs`): the clickable rectangles of the tiles,
// pins, search pill, language chip and module headers, plus the open screen and the language. The
// script clicks those rectangles, reads back the opened screen and checks it against the title the
// reference opens for the same control.
//
// Run it from the parity harness:
//
//   node scripts/gui-parity/desktop-functions.mjs        # needs a preview server (see README)
//
// or import `runFunctionalParity` from a Playwright context.

import fs from 'node:fs';

import { seedDesktop } from './seed-desktop.js';

/** Viewport used for the functional run; wide enough for the full taskbar cluster. */
export const FUNCTIONAL_VIEWPORT = { width: 1280, height: 800 };

/** Polls the Rust parity hook until `predicate` accepts the snapshot. */
async function waitFor(page, predicate, { timeout = 15000, label = 'snapshot' } = {}) {
  const deadline = Date.now() + timeout;
  let last = null;
  while (Date.now() < deadline) {
    last = await read(page);
    if (last && predicate(last)) return last;
    await page.waitForTimeout(120);
  }
  throw new Error(`timed out waiting for ${label}: ${JSON.stringify(last?.state ?? last)}`);
}

/** Reads and parses the Rust parity snapshot. */
async function read(page) {
  return page.evaluate(() => {
    const bindings = window.wasmBindings;
    if (!bindings || typeof bindings.socdof_parity !== 'function') return null;
    try {
      return JSON.parse(bindings.socdof_parity());
    } catch {
      return null;
    }
  });
}

/** Regions of one kind from a snapshot. */
function regions(snapshot, kind) {
  return (snapshot?.regions ?? []).filter((region) => region.kind === kind);
}

/** Center of a region in CSS pixels. */
function center(rect) {
  return { x: rect[0] + rect[2] / 2, y: rect[1] + rect[3] / 2 };
}

/** Double clicks a canvas region: the reference desktop opens apps on a double click. */
async function doubleClickRegion(page, rect) {
  const { x, y } = center(rect);
  await page.mouse.dblclick(x, y);
}

/** Single clicks a canvas region. */
async function clickRegion(page, rect) {
  const { x, y } = center(rect);
  await page.mouse.click(x, y);
}

/** Waits until the desktop is on screen again (no module open, tiles painted). */
async function backToDesktop(page) {
  const snapshot = await waitFor(
    page,
    (snap) =>
      snap.state &&
      snap.state.screen === null &&
      regions(snap, 'tile').length > 0,
    { label: 'desktop' },
  );
  return snapshot;
}

/**
 * Returns to the desktop, reloading the page when a module cannot be left.
 *
 * A reload always lands on the desktop because the screen is not part of the stored state, so the
 * run continues even where a close path is broken. The report records that it was needed.
 */
async function ensureDesktop(page, url) {
  try {
    return { snapshot: await backToDesktop(page), reloaded: false };
  } catch {
    await page.goto(url, { waitUntil: 'load' });
    await waitFor(page, (snap) => snap && snap.state, { timeout: 20000, label: 'app after reload' });
    return { snapshot: await backToDesktop(page), reloaded: true };
  }
}

/** Clicks a control that opens a module and returns the opened header (`slug|title`). */
async function openAndRead(page, rect, label) {
  const before = await read(page);
  await doubleClickRegion(page, rect);
  const opened = await waitFor(
    page,
    (snap) =>
      snap.state &&
      typeof snap.state.screen === 'string' &&
      regions(snap, 'header').length > 0 &&
      regions(snap, 'back').length > 0,
    { label: `screen after ${label}` },
  );
  const header = regions(opened, 'header')[0];
  const back = regions(opened, 'back')[0];
  // `header` is `slug|title` as painted in the module card; it is the target the reference shows in
  // its own header, so the title is taken from there and not from the app label of the tile.
  // The first frames after opening are still settling the card layout; the button is only reliable
  // once the module has painted twice.
  await page.waitForTimeout(500);
  const painted = header ? header.id.split('|').slice(1).join('|') : null;
  return {
    slug: opened.state.screen,
    title: painted ?? opened.state.screenTitle,
    header: header ? header.id : null,
    back,
    leftDesktop: before ? before.state?.screen ?? null : null,
  };
}

/** Closes the open module with its own back button, retrying until the desktop is back. */
async function closeModule(page, back) {
  if (!back) throw new Error('no back button recorded');
  await clickRegion(page, back.rect);
  for (let attempt = 0; attempt < 3; attempt += 1) {
    try {
      return await waitFor(
        page,
        (snap) => snap.state && snap.state.screen === null,
        { timeout: 3000, label: 'desktop after back' },
      );
    } catch {
      // The card can re-lay itself out for a frame after the click; a stale rectangle misses the
      // button, so the next attempt clicks the rectangle of the current frame.
      const snapshot = await read(page);
      const retry = regions(snapshot, 'back')[0];
      if (!retry) break;
      await clickRegion(page, retry.rect);
    }
  }
  return backToDesktop(page);
}

/**
 * Clicks every desktop tile and every taskbar pin, opens the search pill and the language chip, and
 * reports what each control opened.
 *
 * @param {object} options
 * @param {import('playwright').Page} options.rustPage page showing the Rust edition
 * @param {(title: string) => Promise<string>} options.referenceScreen
 *   opens the reference tile with the given title and returns the heading it shows, then closes it
 * @returns {Promise<object>} report with one entry per control
 */
export async function runFunctionalParity({
  rustPage,
  desktopUrl,
  referenceScreens = {},
  phases = ['tiles', 'pins', 'search', 'language'],
  tileSlice = [0, 99],
  pinSlice = [0, 99],
}) {
  const report = { tiles: [], pins: [], search: null, language: null, reloads: [] };
  const run = (phase) => phases.includes(phase);
  await rustPage.bringToFront();
  let desktop = await backToDesktop(rustPage);

  const tiles = run('tiles')
    ? regions(desktop, 'tile').slice(tileSlice[0], tileSlice[1])
    : [];
  for (const tile of tiles) {
    const expected = desktop.state.tiles.find((entry) => entry.slug === tile.id)?.title ?? null;
    let opened = null;
    try {
      opened = await openAndRead(rustPage, tile.rect, tile.id);
    } catch {
      opened = null;
    }
    const reference = expected ? referenceScreens[expected] ?? null : null;
    let closedWithBack = false;
    if (opened) {
      try {
        await closeModule(rustPage, opened.back);
        closedWithBack = true;
      } catch {
        closedWithBack = false;
      }
    }
    report.tiles.push({
      slug: tile.id,
      title: expected,
      opened: opened?.title ?? null,
      header: opened?.header ?? null,
      reference,
      closedWithBack,
      matches:
        opened !== null &&
        opened.slug === tile.id &&
        opened.title === expected &&
        (reference === null || reference === expected),
    });
    const home = await ensureDesktop(rustPage, desktopUrl);
    if (home.reloaded) report.reloads.push(tile.id);
    desktop = home.snapshot;
  }

  const pins = run('pins')
    ? regions(desktop, 'pin').slice(pinSlice[0], pinSlice[1])
    : [];
  for (const pin of pins) {
    const title = desktop.state.tiles.find((entry) => entry.slug === pin.id)?.title ?? null;
    let opened = null;
    try {
      opened = await openAndRead(rustPage, pin.rect, pin.id);
    } catch {
      opened = null;
    }
    let closedWithBack = false;
    if (opened) {
      try {
        await closeModule(rustPage, opened.back);
        closedWithBack = true;
      } catch {
        closedWithBack = false;
      }
    }
    report.pins.push({
      slug: pin.id,
      title,
      opened: opened?.title ?? null,
      closedWithBack,
      matches: opened !== null && opened.slug === pin.id,
    });
    const home = await ensureDesktop(rustPage, desktopUrl);
    if (home.reloaded) report.reloads.push(`pin:${pin.id}`);
    desktop = home.snapshot;
  }

  // Search pill: it opens the command palette over the desktop.
  const search = run('search') ? regions(desktop, 'search')[0] : null;
  if (search) {
    await clickRegion(rustPage, search.rect);
    try {
      const palette = await waitFor(rustPage, (snap) => regions(snap, 'palette').length > 0, {
        label: 'command palette',
      });
      await rustPage.keyboard.type('rech');
      await rustPage.waitForTimeout(400);
      const typed = await read(rustPage);
      const query = regions(typed, 'palette')[0]?.id ?? '';
      await rustPage.keyboard.press('Escape');
      await waitFor(rustPage, (snap) => regions(snap, 'palette').length === 0, {
        label: 'palette closed',
      });
      report.search = { opened: true, query, closed: true };
    } catch (error) {
      report.search = { opened: false, closed: false, error: String(error) };
    }
    const home = await ensureDesktop(rustPage, desktopUrl);
    if (home.reloaded) report.reloads.push('search');
    desktop = home.snapshot;
  }

  // Language chip: it opens the picker and the choice switches the interface.
  const locale = run('language') ? regions(desktop, 'locale')[0] : null;
  if (locale) {
    const before = desktop.state.language;
    await clickRegion(rustPage, locale.rect);
    try {
      const picker = await waitFor(rustPage, (snap) => regions(snap, 'language_row').length > 0, {
        label: 'language picker',
      });
      const rows = regions(picker, 'language_row').map((row) => row.id);
      const english = regions(picker, 'language_row').find((row) => row.id === 'en');
      if (english) {
        await clickRegion(rustPage, english.rect);
        const switched = await waitFor(rustPage, (snap) => snap.state?.language === 'en', {
          label: 'english interface',
        });
        const titles = switched.state.tiles.map((tile) => tile.title);
        // Back to German, so captures and goldens keep their language.
        const home = await ensureDesktop(rustPage, desktopUrl);
        const german = regions(home.snapshot, 'locale')[0];
        await clickRegion(rustPage, german.rect);
        const again = await waitFor(rustPage, (snap) => regions(snap, 'language_row').length > 0, {
          label: 'language picker (second)',
        });
        const de = regions(again, 'language_row').find((row) => row.id === 'de');
        await clickRegion(rustPage, de.rect);
        const restored = await waitFor(rustPage, (snap) => snap.state?.language === 'de', {
          label: 'german interface',
        });
        report.language = {
          before,
          rows,
          switchedTo: 'en',
          englishTitles: titles,
          restoredTo: restored.state.language,
          matches: titles.some((title) => /Invoices|Contacts/.test(title)),
        };
      } else {
        report.language = { before, rows, matches: false, error: 'no english row' };
      }
    } catch (error) {
      report.language = { before, matches: false, error: String(error).slice(0, 200) };
    }
    const home = await ensureDesktop(rustPage, desktopUrl);
    desktop = home.snapshot;
  }

  report.tileCount = regions(desktop, 'tile').length;
  report.failed = [
    ...report.tiles.filter((entry) => !entry.matches).map((entry) => entry.slug),
    ...report.pins.filter((entry) => !entry.matches).map((entry) => `pin:${entry.slug}`),
  ];
  if (report.language && !report.language.matches) report.failed.push('language');
  if (report.search && !report.search.closed) report.failed.push('search');
  report.notClosedWithBack = [
    ...report.tiles.filter((entry) => !entry.closedWithBack).map((entry) => entry.slug),
    ...report.pins.filter((entry) => !entry.closedWithBack).map((entry) => `pin:${entry.slug}`),
  ];
  return report;
}

/**
 * Opens the Rust desktop on a fresh page, seeded from the reference database.
 *
 * The seed has to come from a page of the same origin, so the reference tab writes its own IndexedDB
 * image into the Rust page's storage before the wasm module starts.
 */
export async function openRustDesktop({ referencePage, snapshot, baseUrl, page, viewport = FUNCTIONAL_VIEWPORT }) {
  const image = fs.readFileSync(snapshot).toString('base64');
  await referencePage.evaluate(seedDesktop, image);
  const target = page ?? (await referencePage.context().newPage());
  await target.setViewportSize(viewport);
  await target.goto(new URL('rust/', baseUrl).toString(), { waitUntil: 'load' });
  await waitFor(target, (snap) => snap && snap.state && snap.state.signedIn, {
    timeout: 25000,
    label: 'signed-in desktop',
  });
  return target;
}

/**
 * Reference side of the comparison: walks the reference desktop once and records the heading each
 * tile opens.
 *
 * The reference is a DOM app that must be the focused tab to paint, so it is measured in its own
 * pass before the Rust pass runs; the two passes never share the foreground. Returns a map from the
 * tile title to the heading the module shows.
 */
export async function collectReferenceScreens(page, titles) {
  await page.bringToFront();
  const screens = {};
  for (const title of titles) {
    if (!title) continue;
    const tile = page.getByRole('button', { name: title, exact: true }).first();
    if (!(await tile.count())) continue;
    await tile.dblclick({ force: true });
    await page.waitForTimeout(900);
    screens[title] = await page.evaluate(() => {
      const element = document.querySelector('main h1, h1, main h2, h2');
      return element ? element.textContent.trim() : null;
    });
    const back = page.getByRole('button', { name: /zurück|back/i }).first();
    if (await back.count()) {
      await back.click({ force: true });
    } else {
      await page.keyboard.press('Escape');
    }
    await page.waitForTimeout(700);
  }
  return screens;
}

/**
 * Reads the reference desktop: the twelve launcher tiles and the taskbar pins, with their labels.
 *
 * This is the reference's own DOM, so the comparison does not depend on clicking through a second
 * browser tab: the Rust tiles must carry the same labels in the same order and the same pins.
 */
export async function readReferenceDesktop(page) {
  await page.bringToFront();
  return page.evaluate(() => {
    const all = [...document.querySelectorAll('button')];
    const tiles = all.filter(
      (button) => button.className.includes('w-24') && button.className.includes('flex-col'),
    );
    const tray = all.filter((button) => button.className.includes('h-9'));
    return {
      tiles: tiles.map((button) => (button.innerText || '').replace(/\s+/g, ' ').trim()),
      tray: tray
        .map((button) => (button.getAttribute('title') || button.innerText || '').trim())
        .map((label) => label.replace(/\s*\((Geöffnet|Aktiv)\)\s*$/, ''))
        .filter((label) => label && !/^(Start|Apps, Kontakte|Task-Ansicht|Weitere Optionen)/.test(label)),
    };
  });
}

/** Normalizes a desktop tile label for the comparison (`SUN 29 Kalender` -> `Kalender`). */
function normalizeTile(label) {
  return label.replace(/^[A-Z]{3}\s+\d{1,2}\s+/, '').trim();
}

/**
 * Compares the Rust desktop with the reference labels.
 *
 * The calendar tile carries the live weekday and day number in the reference, so both sides are
 * compared without that prefix.
 */
export function compareWithReference(report, reference) {
  const rustTiles = report.tiles.map((entry) => entry.title);
  const referenceTiles = reference.tiles.map(normalizeTile);
  const rustPins = report.pins.map((entry) => entry.title);
  const referencePins = reference.tray.map(normalizeTile);
  const tileOrderMatches =
    rustTiles.length === referenceTiles.length &&
    rustTiles.every((title, index) => title === referenceTiles[index]);
  const pinOrderMatches =
    rustPins.length === referencePins.length &&
    rustPins.every((title, index) => title === referencePins[index]);
  return {
    referenceTiles,
    referencePins,
    tileOrderMatches,
    pinOrderMatches,
    matches: tileOrderMatches && pinOrderMatches,
  };
}

/** Number of desktop tiles a freshly seeded account of the given kind shows. */
export async function countTiles(page) {
  const desktop = await backToDesktop(page);
  return regions(desktop, 'tile').length;
}
