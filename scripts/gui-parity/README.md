# Desktop parity capture

The measurement compares the TypeScript reference (`/`) with the Rust edition (`/rust/`) on the same
viewport, in the same theme, without walking the setup wizard by hand.

1. Build the database image once:
   `cargo run -p socdof-ui --bin socdof-ui-seed-sheet -- target/desktop-parity.snapshot`
2. On `/rust/`, evaluate `seedDesktop(base64)` from `seed-desktop.js` (it writes the image into
   IndexedDB `socdof` / `app` / `sqlite`) and reload — the host restores the seeded administrator with
   auto login, the company profile and the demo records, so the app opens on the desktop every time.
3. On `/` (TypeScript) the setup is kept in IndexedDB and localStorage; set
   `odoo_desktop_icon_positions` and `socdof_theme_mode` once, reload, and the reference opens on the
   same twelve-icon desktop (the list comes from `SETUP_CORE_MODULES` plus the chosen template, see
   `AuthGate.tsx:173-183`; the seed marks the account as `business`).
4. Set both pages to `896 × 961` CSS pixels (device pixel ratio 2), capture both themes by toggling
   the tray moon in each app, then diff with Pillow: mean deviation, share of identical pixels and
   share within 24/255, plus the same numbers for the tray band (`y >= height - 96`). The live clock
   box (`x 1560-1790`, `y 1830-1922` in the 1792 x 1922 image) is excluded unless both captures are
   taken in the same wall-clock second.

The snapshot is reproducible: the seed binary writes the same rows for the same timestamp, and the
image only lives in the browser profile, never in the repository.
