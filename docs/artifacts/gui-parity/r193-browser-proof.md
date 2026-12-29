# Browser-Beleg Runde 193 (2026-12-29)

Web-Build `trunk build --release`, ausgeliefert über `python -m http.server 3001 --bind 127.0.0.1 --directory crates/web/dist`.
Konto: „Ada Tester“ (`ada193`, Passwort `Testpass123`, Sicherheitsantwort `Fido`, Firma Muster GmbH, Geschäftskonto) mit zwei im Web-Build über **Produkte** angelegten Artikeln: **Kaffee** (`K-001`, Bestand 10 Stk) und **Tee** (`T-001`, Bestand 4 Stk), jeweils über „Bestand buchen“ → Wareneingang gebucht. Viewport 1024×659. Alle Schritte mit echten Klicks und Tastendrücken im Web-Build.

## Teil 1 — App-Store-Karte „Öffnen“ im Web-Host (behoben)

Ursache: Der Web-Host wertete `AppStoreState::open_request` nicht aus; „Öffnen“ setzte nur die Anfrage, ohne ein Fenster zu öffnen. Behebung in `crates/web/src/lib.rs`: Bei `open_request` öffnet der Host das Modul wie eine Desktop-Kachel (`open_screen`, Fenster über `Window::new`/`windows.open`, `windows.focus`); nicht aktive Module bleiben zu und melden `permission_denied`. Die Benutzeransicht wurde in beiden Themes **regulär über den „Öffnen“-Knopf der Karte „Benutzer“** geöffnet, nicht über den Vorschau-Haken.

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r193-10-appstore-suche-benutzer-hell.png` | Hell, App Store mit Suche „Benutzer“ | Karte **Benutzer** (v26.0.0 · Inklusive, **Aktiv**) mit Knopf **Öffnen** und **Deaktivieren** |
| `r193-11-appstore-benutzer-geoeffnet-hell.png` | Hell, nach Klick auf **Öffnen** | Fenster **Benutzer** mit „Benutzerverwaltung“, **1 Konto**, Zeile **Ada Tester / ada193 / Administrator / Aktiv** |
| `r193-12-appstore-filter-leer-hell.png` | Hell, Filter `xyz` | **Keine Benutzer gefunden** mit **Filter zurücksetzen** |
| `r193-17-appstore-suche-benutzer-dunkel.png` | Dunkel, App Store mit Suche „Benutzer“ | Karte **Benutzer** mit Knopf **Öffnen** |
| `r193-18-appstore-benutzer-geoeffnet-dunkel.png` | Dunkel, nach Klick auf **Öffnen** | Fenster **Benutzer** mit **Ada Tester / ada193 / Administrator / Aktiv** |
| `r193-19-appstore-filter-leer-dunkel.png` | Dunkel, Filter `xyz` | **Keine Benutzer gefunden** mit **Filter zurücksetzen** |

## Teil 2 — Neue Funktion: Inventur im Lager

Design: Knopf **Inventur** in der Lager-Kopfzeile öffnet den Vordergrunddialog **Inventur zählen** mit einer Zeile je Artikel (Artikel mit SKU, Buchbestand, Eingabefeld **Gezählt**, live berechnete **Differenz**). Leere Felder gelten als nicht gezählt. **Inventur buchen** schreibt alle Abweichungen in einer Transaktion: Fehlbestand als `Physisches Lager → Inventurverlust`, Mehrbestand als `Lieferanten → Physisches Lager`, Beleg `Inventur 29.12.2026`; ohne Abweichung wird nichts gebucht und der Hinweis „Keine Abweichungen gefunden – nichts gebucht.“ erscheint. Ungültige Eingaben (keine ganze Zahl, negativ) melden „Bitte eine ganze Zahl ab 0 eingeben.“ und lassen den Dialog offen. Die Buchung nutzt das bestehende Journal und die Bestandslogik, das Schema bleibt v36.

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r193-01-lager-bestand-hell.png` | Hell, Lager mit zwei Artikeln | Kopf mit **Inventur**, **CSV exportieren**, **Bewegung erfassen**; Bestände **Kaffee 10 Stk**, **Tee 4 Stk**; Kennzahlen 0 |
| `r193-02-inventur-dialog-hell.png` | Hell, Dialog **Inventur zählen** | Hinweis, Tabelle mit **Kaffee / K-001 / 10 Stk** und **Tee / T-001 / 4 Stk**, leere Zählfelder, **Inventur buchen** / **Abbrechen** |
| `r193-03-inventur-keine-abweichung-hell.png` | Hell, Zählung 10 und 4 | Differenzen **0** und **0** |
| `r193-04-inventur-nichts-gebucht-hell.png` | Hell, nach **Inventur buchen** ohne Abweichung | Badge **Keine Abweichungen gefunden – nichts gebucht.**, Bestände unverändert 10/4, Kennzahlen 0, Journal leer |
| `r193-05-inventur-fehleingabe-hell.png` | Hell, Eingabe `x` | Zählfeld mit `x`, Differenz **—** |
| `r193-06-inventur-fehlerhinweis-hell.png` | Hell, nach **Inventur buchen** mit `x` | Badge **Bitte eine ganze Zahl ab 0 eingeben.**, Dialog bleibt offen, nichts gebucht |
| `r193-07-inventur-abweichungen-hell.png` | Hell, Zählung 7 und 6 | Differenzen **-3** (Kaffee) und **+2** (Tee) |
| `r193-08-inventur-gebucht-hell.png` | Hell, nach **Inventur buchen** | Badge **Inventur gebucht.**, Bestände **Kaffee 7 Stk**, **Tee 6 Stk**, Kennzahlen **Gesamtbuchungen 2**, **Bestandskorrekturen 3** |
| `r193-09-inventur-journal-hell.png` | Hell, Journal | Zeilen **Inventur 29.12.2026**: Tee **Lieferanten → Physisches Lager +2**, Kaffee **Physisches Lager → Inventurverlust −3** |
| `r193-13-inventur-dialog-dunkel.png` | Dunkel, Dialog **Inventur zählen** | Bestände **Kaffee 7 Stk**, **Tee 6 Stk** |
| `r193-14-inventur-abweichungen-dunkel.png` | Dunkel, Zählung 6 und 7 | Differenzen **-1** und **+1** |
| `r193-15-inventur-gebucht-dunkel.png` | Dunkel, nach **Inventur buchen** | Badge **Inventur gebucht.**, Bestände **Kaffee 6 Stk**, **Tee 7 Stk**, Kennzahlen **Gesamtbuchungen 4**, **Inventareingänge 3**, **Bestandskorrekturen 4** |
| `r193-16-inventur-journal-dunkel.png` | Dunkel, Journal | Vier Zeilen **Inventur 29.12.2026**: Kaffee **−1**, Tee **+1**, Tee **+2**, Kaffee **−3** (jeweils mit Herkunft/Ziel) |

## Konsole

0 JS-Ausnahmen (`pageerror`: 0, `console.error`: 0 außer dem 404 für `/favicon.ico`, das der Server nicht ausliefert).

## Prüfungen

- `cargo fmt --all -- --check`: grün
- Clippy `socdof-core`, `socdof-ui`, `socdof-app`, `socdof-cli` mit `--all-targets -D warnings` und `socdof-web` (wasm32) mit `-D warnings`: grün
- `cargo test -p socdof-core`: grün (inkl. neuer Inventur-Domänen- und Batch-Tests)
- `cargo test -p socdof-ui --lib`: 664 grün (inkl. zwei neuer Inventur-Tests)
- `cargo test -p socdof-ui --test visual`: 2/2 grün, Goldens unverändert
- `cd crates/web && trunk build --release`: grün
- `node freebuff-status/render.mjs`: Statusfenster aktualisiert

## Offen

- Native Sichtprüfung der Inventur (Dialog, Buchung, Journal) am echten Fenster bleibt offen.
- Neu gefunden, außerhalb dieser Runde: `AppStoreState::folder_request` („Desktop-Ordner“ je App-Paket) wertet der Web-Host ebenfalls nicht aus; das legt im Browser keinen Ordner auf den Desktop. In `TODO.md` notiert.
