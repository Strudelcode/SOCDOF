# Browser-Beleg Runde 191 (2026-12-26)

Web-Build `trunk build --release`, ausgeliefert über `python3 -m http.server 3001 --directory crates/web/dist`.
Frisches Konto „Ada Tester“ (`ada191`, Passwort `Testpass123!`, Sicherheitsantwort `Fido`) über die Einrichtung angelegt (Deutsch, Firma Muster GmbH, Hauptstrasse 1, 12345 Musterstadt). Viewport 1024×659. Alle Schritte mit echten Klicks und Tastendrücken im Web-Build. Abschließende Prüfung mit `page.on('pageerror')` und `page.on('console')`: 0 JS-Ausnahmen.

## Teil 1 — Serienrechnungen: vollständiger Ablauf hell und dunkel

Vorlage-Rechnung im Web-Build erstellt: Kontakte → Neuer Kontakt „Muster GmbH“ (Name und Firma) → Speichern; Rechnungen → Neue Rechnung → Position „Wartungspauschale“, Menge 1, Einzelpreis 150 → Als Entwurf speichern. Ergebnis: **2026-0001**, Muster GmbH, 178,50 € brutto, Entwurf.

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r191-serien-leer-hell.png` | Hell, Serienrechnungen leer | Toolbar mit **Neue Serie**, **Fällige erzeugen**, **Rechnungen**; Leerzustand mit **Erste Serie anlegen** |
| `r191-serien-dialog-hell.png` | Hell, Dialog **Neue Serie** | Vorlage-Rechnung **2026-0001 · Muster GmbH · 178,50 €** gewählt, Bezeichnung, Datum 26.12.2026, Intervalle, **Erste Serie anlegen** |
| `r191-serien-aktiv-hell.png` | Hell, Serie angelegt | „Serie angelegt“, Karte **Serie 2026-0001** / Muster GmbH, **178,50 €**, **Aktiv**, Monatlich, Nächste Ausführung 26.12.2026 |
| `r191-serien-faellig-hell.png` | Hell, **Fällige erzeugen** | „Rechnung aus Serie erzeugt“, Nächste Ausführung **26.01.2027**, Letzte Rechnung **INV/2026/0001** |
| `r191-serien-pausiert-hell.png` | Hell, **Pausieren** | „Serie gespeichert“, Badge **Pausiert**, Knopf **Fortsetzen** |
| `r191-serien-fortgesetzt-hell.png` | Hell, **Fortsetzen** | Badge **Aktiv**, Knopf **Pausieren** |
| `r191-serien-loeschen-hell.png` | Hell, **Löschen** | Rückfrage „Serie löschen?“ mit **Löschen** und **Abbrechen** |
| `r191-serien-geloescht-hell.png` | Hell, gelöscht | „Serie gelöscht“, Leerzustand **Erste Serie anlegen** |
| `r191-serien-leer-dunkel.png` | Dunkel, leer | Leerzustand dunkel |
| `r191-serien-dialog-dunkel.png` | Dunkel, Dialog | Vorlage-Rechnung **2026-0001**, Datum 26.12.2026 |
| `r191-serien-aktiv-dunkel.png` | Dunkel, angelegt | „Serie angelegt“, Karte **Aktiv** |
| `r191-serien-faellig-dunkel.png` | Dunkel, fällig erzeugt | „Rechnung aus Serie erzeugt“, Nächste 26.01.2027, Letzte Rechnung **INV/2026/0002** |
| `r191-serien-pausiert-dunkel.png` | Dunkel, pausiert | Badge **Pausiert**, **Fortsetzen** |
| `r191-serien-fortgesetzt-dunkel.png` | Dunkel, fortgesetzt | Badge **Aktiv** |
| `r191-serien-loeschen-dunkel.png` | Dunkel, Löschdialog | Rückfrage „Serie löschen?“ |
| `r191-serien-geloescht-dunkel.png` | Dunkel, gelöscht | „Serie gelöscht“, Leerzustand |
| `r191-serien-rechnungen-bleiben-dunkel.png` | Dunkel, Rechnungsjournal | **3 Einträge** nach dem Löschen der Serien: die manuelle Rechnung und die beiden aus Serien erzeugten Entwürfe bleiben erhalten |

### Gefundener und behobener Fehler aus Runde 190

Der Serien-Dialog aus Runde 190 öffnete sich im Browser nicht. Ursache: Die Dialog-Closure gab `!cancel` zurück; `modal_foreground` wertet den Rückgabewert als „Schließen angefordert“ und startete sofort die Ausblendung. Der Löschdialog gab `!delete && !cancel` zurück und hatte denselben Fehler. Beide Dialoge geben jetzt `false` zurück, schließen über `begin_dialog_close` (Escape und Abbrechen) und räumen erst nach dem Ende der Ausblendung auf. Damit sind Dialog, Anlegen, Fällige erzeugen, Pausieren, Fortsetzen und Löschen im Browser vollständig belegt.

## Teil 2 — Neue Funktion: Serienbestellungen (Einkauf)

Vorlage-Bestellung im Web-Build über Einkauf → **+ Neue Bestellung anlegen** erstellt: Lieferant Muster GmbH, Notiz „Bürobedarf“, Position „Kopierpapier“, Menge 10, Einkaufspreis 5 €, MwSt. 19 % → Speichern. Ergebnis **BE-2026-0001**, 5,95 € brutto, Entwurf.

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r191-serienbestellung-leer-hell.png` | Hell, Einkauf → **Serienbestellungen**, leer | Neue Schaltfläche **Serienbestellungen** in der Bestellliste; Leerzustand mit **Erste Serie anlegen** |
| `r191-serienbestellung-leer-dunkel.png` | Dunkel, leer | Leerzustand dunkel |
| `r191-serienbestellung-dialog-dunkel.png` | Dunkel, Dialog **Neue Serie** | Vorlage-Bestellung **BE-2026-0001 · Muster GmbH · 5,95 €**, Bezeichnung Bürobedarf, Datum 26.12.2026, Intervalle |
| `r191-serienbestellung-aktiv-dunkel.png` | Dunkel, angelegt | „Serie angelegt“, Karte **Bürobedarf** / Muster GmbH, **5,95 €**, **Aktiv**, Monatlich, Nächste 26.12.2026 |
| `r191-serienbestellung-faellig-dunkel.png` | Dunkel, **Fällige erzeugen** | „Bestellung aus Serie erzeugt“, Nächste Ausführung **26.01.2027**, Letzte Bestellung **BE-2026-0002** |
| `r191-serienbestellung-pausiert-dunkel.png` | Dunkel, **Pausieren** | „Serie gespeichert“, Badge **Pausiert**, Knopf **Fortsetzen** |
| `r191-serienbestellung-fortgesetzt-dunkel.png` | Dunkel, **Fortsetzen** | Badge **Aktiv** |
| `r191-serienbestellung-loeschen-dunkel.png` | Dunkel, **Löschen** | Rückfrage „Serie löschen?“ |
| `r191-serienbestellung-geloescht-dunkel.png` | Dunkel, gelöscht | „Serie gelöscht“, Leerzustand |
| `r191-serienbestellung-bestellungen-bleiben-dunkel.png` | Dunkel, Bestellliste | **Entwurf (2)**: die Vorlage-Bestellung und die aus der Serie erzeugte Bestellung bleiben nach dem Löschen erhalten |

Der komplette Ablauf ist im Browser dunkel belegt; hell ist der Einstieg (Liste mit neuer Schaltfläche und Leerzustand) belegt. Der UI-Test `recurring_purchase_schedules_create_orders_pause_resume_and_delete` deckt den Ablauf zusätzlich für alle Schritte ab.

## Konsole

0 JS-Ausnahmen (`pageerror`: 0, `console.error`: 0) nach den Klicks in Rechnungen und Einkauf.

## Prüfungen

- `cargo fmt --all -- --check`: grün
- Clippy `socdof-core`, `socdof-ui`, `socdof-app`, `socdof-cli` und `socdof-web` (wasm32) mit `-D warnings`: grün
- `cargo test -p socdof-core`: grün (u. a. 5 neue Serienbestellungs-Tests)
- `cargo test -p socdof-ui --lib purchases::`: 15 grün (inkl. neuem Serienbestellungs-Test)
- `cargo test -p socdof-ui --test visual`: 2 grün; 8 Goldens der Einkaufs-Szenen (hell/dunkel × de/en/fr/es) wegen der Schaltfläche „Serienbestellungen“ neu erzeugt und ohne Update-Modus bestätigt
- `cd crates/web && trunk build --release`: grün
- `node freebuff-status/render.mjs`: Statusfenster aktualisiert

## Offen

- Native Sichtprüfung der neuen Dialoge bleibt offen.
- Serienbestellungen hell nur als Einstieg belegt (voller Ablauf dunkel).

