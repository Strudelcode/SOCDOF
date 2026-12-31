# Browser-Beleg Runde 194 (2026-12-30/31)

Web-Build `trunk build --release`, ausgeliefert über `python -m http.server --bind 127.0.0.1 --directory crates/web/dist`.
Konto: gesäter Geschäftskonto-Arbeitsplatz (SOCDOF Demo GmbH, Geschäftskonto, 12 Desktop-Kacheln, hell und dunkel je Lauf über `socdof-ui-seed-sheet` vorbereitet und in IndexedDB unter `folder:/SOCDOF` abgelegt). Viewport 1024×659. Alle Schritte mit echten Klicks und Tastendrücken im Web-Build.

## Teil 1 — App-Store-Karte „Desktop-Ordner“ im Web-Host (behoben)

Ursache: Der Web-Host wertete `AppStoreState::folder_request` nicht aus; der Knopf „Desktop-Ordner“ setzte nur die Anfrage, ohne einen Ordner auf dem Desktop anzulegen.

Behebung: `crates/web/src/desktop_folders.rs` kapselt den browserfreien Pfad (`bundle`, `create_bundle_folder`): Sucht das Paket über `socdof_core::app_store::BUNDLES`, bildet die Modul-Slugs auf `AppId` ab und legt den Ordner mit `FolderSet::free_cell` auf die nächste freie Zelle. Der Web-Host (`crates/web/src/lib.rs`) ruft den Pfad bei gesetzter `folder_request` auf, nimmt den übersetzten Ordner-Namen aus `bundle.folder_key` und speichert über `save_desktop_state(..., folders = true, ...)` in `settings_service::save_desktop_layout`. Beim Anmelden stellt der Host die Ordner wie bisher aus `DesktopLayout::folders` wieder her.

Ablauf im Browser: Desktop → Kachel **App Store** → Reiter **App-Pakete (4)** → Scrollen zur ersten Paketkarte **Schule & Bildung** → Klick **Desktop-Ordner** → Escape zurück zum Desktop → Ordnerkachel **Schule & Bildung** liegt auf der nächsten freien Zelle → Seite neu laden → Ordnerkachel ist weiter da → Klick auf die Kachel öffnet den Ordner mit **Tabellen, Kalender, Handbuch, Texteditor, Kontakte** (5 Module, wie im Paket definiert).

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r194-01-appstore-pakete-hell.png` | Hell, Reiter **App-Pakete (4)** | Paketkarten **Schule & Bildung** (4/5) und **Handel & ERP Starter** (5/5), je mit Knopf **Desktop-Ordner** |
| `r194-02-desktop-ordner-hell.png` | Hell, nach **Desktop-Ordner** und Escape | Neue Ordnerkachel **Schule & Bildung** mit Vorschau-Symbolen neben den Desktop-Kacheln |
| `r194-03-nach-neuladen-hell.png` | Hell, nach Seiten-Neuladen | Ordnerkachel **Schule & Bildung** unverändert auf derselben Zelle erhalten |
| `r194-04-ordner-geoeffnet-hell.png` | Hell, Ordner geöffnet | Dialog **Schule & Bildung** mit Reiter **Apps & Module 5** und den Modulen **Tabellen, Kalender, Handbuch, Texteditor, Kontakte** |
| `r194-05-appstore-pakete-dunkel.png` | Dunkel, Reiter **App-Pakete (4)** | Paketkarten mit **Desktop-Ordner** |
| `r194-06-desktop-ordner-dunkel.png` | Dunkel, nach **Desktop-Ordner** und Escape | Neue Ordnerkachel **Schule & Bildung** auf dem Desktop |
| `r194-07-nach-neuladen-dunkel.png` | Dunkel, nach Seiten-Neuladen | Ordnerkachel **Schule & Bildung** weiter erhalten |
| `r194-08-ordner-geoeffnet-dunkel.png` | Dunkel, Ordner geöffnet | Dialog **Schule & Bildung** mit **Tabellen, Kalender, Handbuch, Texteditor, Kontakte** |

Zusätzlich während des Laufs über den Parity-Hook geprüft: `folders-before` 0, nach dem Klick `folder-1` auf `[232, 24, 96, 108]`, nach Neuladen weiterhin `folder-1` auf derselben Zelle.

## Teil 2 — Neue Funktion: Serientermine im Kalender

Design: Der Knopf **Serientermine** in der Kalender-Leiste öffnet die Liste der Serien. „Neue Serie“ öffnet den Dialog mit Vorlage-Termin (Titel, Ort, Notizen, Kategorie, Dauer und Kontakt werden übernommen), Bezeichnung, nächstem Datum (`TT.MM.JJJJ`) und Rhythmus (wöchentlich, monatlich, vierteljährlich, jährlich). Die Karten zeigen Name, Vorlagentitel, Rhythmus, **Aktiv**/**Pausiert**, nächstes Datum und letzten Lauf; Aktionen **Jetzt erzeugen**, **Pausieren**/**Fortsetzen** und **Löschen** mit Rückfrage. **Fällige erzeugen** legt für jede vergangene Periode einen Termin an (höchstens 24 pro Durchlauf) und schreibt den Plan fort; kollidierende Uhrzeiten werden abgewiesen bzw. übersprungen, Ganztags-Termine dürfen sich überlappen. Erzeugte Termine bleiben erhalten, wenn die Serie gelöscht wird. Die Serie liegt in der neuen Tabelle `recurring_appointments` (Schema v37).

Ablauf im Browser (hell und dunkel gleich): **Kalender** → **Neuer Termin** → Titel „Wöchentliches Team-Meeting“ → **Speichern** → **Zurück** → **Serientermine** (leere Liste mit „Erste Serie anlegen“) → **Neue Serie** → ungültiges Datum `32.11.2026` → **Speichern** meldet „Bitte ein gültiges Datum eingeben (TT.MM.JJJJ).“ und der Dialog bleibt offen → Datum `30.12.2026`, Rhythmus **Wöchentlich** → **Speichern** → Karte erscheint → **Fällige erzeugen** → neuer Termin, nächste Ausführung `06.01.2027 09:00`, letzter Lauf `31.12.2026` → **Pausieren** (Status **Pausiert**, Knopf **Fortsetzen**) → **Löschen** → Rückfrage **Serientermin löschen?** → **Löschen** → leere Liste → **Kalender** zeigt weiter **2 Termine** (Vorlage und erzeugter Termin).

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r194-09-kalender-termin-hell.png` | Hell, Kalender nach dem Anlegen der Vorlage | Badge **Termin gespeichert**, Knopf **Serientermine** neben **Neuer Termin**, Kopf „1 Termin(e)…“ |
| `r194-10-serientermine-leer-hell.png` | Hell, Serienliste leer | **Kalender**, **Fällige erzeugen**, **Neue Serie**; Leerzustand **Noch keine Serientermine** mit **Erste Serie anlegen** |
| `r194-11-neue-serie-dialog-hell.png` | Hell, Dialog **Neue Serie** | Vorlage-Termin **Wöchentliches Team-Meeting**, Bezeichnung, nächstes Datum `31.12.2026`, Rhythmus-Auswahl, **Speichern**/**Abbrechen** |
| `r194-12-serientermin-fehler-datum-hell.png` | Hell, ungültiges Datum `32.11.2026` | Fehlermeldung im Dialog, Dialog bleibt offen |
| `r194-13-serientermin-angelegt-hell.png` | Hell, Serie gespeichert | Badge **Serientermin angelegt**, Karte **Wöchentliches Team-Meeting**, **Wöchentlich**, **Aktiv**, nächste Ausführung `30.12.2026 09:00` |
| `r194-14-serientermin-faellig-hell.png` | Hell, nach **Fällige erzeugen** | Badge **Termin aus Serie erzeugt**, nächste Ausführung `06.01.2027 09:00`, letzter Lauf `31.12.2026` |
| `r194-15-serientermin-pausiert-hell.png` | Hell, nach **Pausieren** | Badge **Serientermin gespeichert**, Status **Pausiert**, Knopf **Fortsetzen** |
| `r194-16-serientermin-loeschen-dialog-hell.png` | Hell, Löschdialog | **Serientermin löschen?** mit Hinweis, **Löschen**/**Abbrechen** |
| `r194-17-serientermin-geloescht-hell.png` | Hell, nach dem Löschen | Badge **Serientermin gelöscht**, wieder Leerzustand **Noch keine Serientermine** |
| `r194-18-kalender-nach-serientermin-hell.png` | Hell, Kalender danach | Kopf **2 Termine**, Vorlage und erzeugter Termin sind erhalten |
| `r194-19-serientermine-leer-dunkel.png` | Dunkel, Serienliste leer | **Noch keine Serientermine** mit **Erste Serie anlegen** |
| `r194-20-neue-serie-dialog-dunkel.png` | Dunkel, Dialog **Neue Serie** | Vorlage, Bezeichnung, Datum, Rhythmus |
| `r194-21-serientermin-angelegt-dunkel.png` | Dunkel, Serie gespeichert | Karte **Wöchentliches Team-Meeting**, **Wöchentlich**, **Aktiv**, nächste Ausführung `30.12.2026 09:00` |
| `r194-22-serientermin-faellig-dunkel.png` | Dunkel, nach **Fällige erzeugen** | Badge **Termin aus Serie erzeugt**, nächste Ausführung `06.01.2027 09:00`, letzter Lauf `31.12.2026` |
| `r194-23-serientermin-pausiert-dunkel.png` | Dunkel, nach **Pausieren** | Status **Pausiert**, Knopf **Fortsetzen** |
| `r194-24-serientermin-loeschen-dialog-dunkel.png` | Dunkel, Löschdialog | **Serientermin löschen?** mit **Löschen**/**Abbrechen** |
| `r194-25-serientermin-geloescht-dunkel.png` | Dunkel, nach dem Löschen | Badge **Serientermin gelöscht**, Leerzustand |
| `r194-26-kalender-nach-serientermin-dunkel.png` | Dunkel, Kalender danach | Kopf **2 Termine**, beide Termine erhalten |

## Konsole

0 JS-Ausnahmen (`pageerror`: 0, `console.error`: 0 außer dem 404 für `/favicon.ico`, das der Server nicht ausliefert).

## Prüfungen

- `cargo fmt --all -- --check`: grün
- Clippy `socdof-core`, `socdof-ui`, `socdof-app`, `socdof-cli` mit `--all-targets -D warnings`, `socdof-ui --features dialogs`, `socdof-web` (Host und wasm32) mit `-D warnings`: grün
- `cargo test -p socdof-core`: grün (519 plus Integrationstests)
- `cargo test -p socdof-ui --lib`: 666 grün
- `cargo test -p socdof-ui --test visual`: 2/2 grün, Kalender-Goldens um den Knopf „Serientermine“ erneuert
- `cargo test -p socdof-web`: 4 grün, inkl. `desktop_folders` (2 Tests: Ordner auf freier Zelle, Bundle-Module, Layout-Speicherung und Wiederherstellung, alle vier Pakete)
- `cd crates/web && trunk build --release`: grün
- `node freebuff-status/render.mjs`: Statusfenster aktualisiert
