// Seeds the browser database of the Rust edition so every parity capture opens on the desktop.
//
// The web host keeps its SQLite image in IndexedDB (`socdof` / `app` / `sqlite`) and restores the
// session, the company profile and the demo records from it. Writing that image before the first
// load skips the setup wizard, so a measurement run never has to click through language, account and
// company again.
//
// Build the image once:
//
//   cargo run -p socdof-ui --bin socdof-ui-seed-sheet -- target/desktop-parity.snapshot
//
// Then run this snippet on the `/rust/` origin (the Playwright runner used for the captures evaluates
// it through `page.evaluate`), before the app boots:
//
//   const image = Buffer.from(fs.readFileSync('target/desktop-parity.snapshot')).toString('base64');
//   await page.evaluate(seedDesktop, image);
//   await page.reload({ waitUntil: 'load' });
//
// `seedDesktop` is exported for that call and can also be pasted into the devtools console.

export async function seedDesktop(base64) {
  const bytes = Uint8Array.from(atob(base64), (char) => char.charCodeAt(0));
  const database = await new Promise((resolve, reject) => {
    const request = indexedDB.open('socdof', 1);
    request.onupgradeneeded = () => {
      if (!request.result.objectStoreNames.contains('app')) {
        request.result.createObjectStore('app');
      }
    };
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
  await new Promise((resolve, reject) => {
    const transaction = database.transaction('app', 'readwrite');
    transaction.objectStore('app').put(bytes, 'sqlite');
    transaction.oncomplete = () => resolve();
    transaction.onerror = () => reject(transaction.error);
  });
  database.close();
  // The desktop host stores its own preferences beside the database; a stale language flag would
  // reopen the wizard even though the image already carries the account.
  localStorage.setItem('socdof_language_initialized', 'true');
  localStorage.setItem('socdof_language', 'de');
  return bytes.length;
}
