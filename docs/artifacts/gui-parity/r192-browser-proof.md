# Browser-Beleg Runde 192 (2026-12-29)

Web-Build `trunk build --release`, ausgeliefert über `python3 -m http.server 3001 --directory crates/web/dist`.
Konten: „Ada Tester“ (`ada192`, Passwort `Testpass123`, Sicherheitsantwort `Fido`, Firma Muster GmbH) und „Leer Nutzer“ (`leer192`, Passwort `Testpass123`, Einrichtung ohne Firmendaten). Viewport 1024×659. Alle Schritte mit echten Klicks und Tastendrücken im Web-Build. Abschließende Prüfung mit `page.on('pageerror')` und `page.on('console')`: 0 JS-Ausnahmen.

## Teil 1 — Serienbestellungen: vollständiger Ablauf hell und dunkel

Vorlage-Bestellung im Web-Build über Einkauf → **+ Neue Bestellung anlegen** erstellt: Lieferant Muster GmbH, Notiz „Bürobedarf“, Position „Kopierpapier“, Menge 10, Einkaufspreis 5 €, MwSt. 19 % → Speichern. Ergebnis **BE-2026-0001**, 5,95 € brutto, Entwurf.

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r192-01-serienbestellung-leer-hell.png` | Hell, Einkauf → **Serienbestellungen**, leer | Neue Schaltfläche **Serienbestellungen** in der Bestellliste; Leerzustand mit **Erste Serie anlegen** |
| `r192-02-serienbestellung-dialog-hell.png` | Hell, Dialog **Neue Serie** | Vorlage-Bestellung **BE-2026-0001 · Muster GmbH · 5,95 €**, Bezeichnung, Datum 29.12.2026, Intervalle |
| `r192-03-serienbestellung-aktiv-hell.png` | Hell, angelegt | „Serie angelegt“, Karte **Bürobedarf** / Muster GmbH, **5,95 €**, **Aktiv**, Monatlich, Nächste 29.12.2026 |
| `r192-04-serienbestellung-faellig-hell.png` | Hell, **Fällige erzeugen** | „Bestellung aus Serie erzeugt“, Nächste Ausführung **29.01.2027**, Letzte Bestellung **BE-2026-0002** |
| `r192-05-serienbestellung-pausiert-hell.png` | Hell, **Pausieren** | „Serie gespeichert“, Badge **Pausiert**, Knopf **Fortsetzen** |
| `r192-06-serienbestellung-fortgesetzt-hell.png` | Hell, **Fortsetzen** | Badge **Aktiv** |
| `r192-07-serienbestellung-loeschen-hell.png` | Hell, **Löschen** | Rückfrage „Serie löschen?“ mit **Löschen** und **Abbrechen** |
| `r192-08-serienbestellung-geloescht-hell.png` | Hell, gelöscht | „Serie gelöscht“, Leerzustand **Erste Serie anlegen** |
| `r192-09-serienbestellung-bestellungen-bleiben-hell.png` | Hell, Bestellliste | **Entwurf (2)**: Vorlage-Bestellung und erzeugte Bestellung bleiben erhalten |
| `r192-10-serienbestellung-leer-dunkel.png` | Dunkel, leer | Leerzustand dunkel |
| `r192-11-serienbestellung-dialog-dunkel.png` | Dunkel, Dialog | Vorlage-Bestellung **BE-2026-0001**, Datum 29.12.2026 |
| `r192-12-serienbestellung-aktiv-dunkel.png` | Dunkel, angelegt | „Serie angelegt“, Karte **Aktiv** |
| `r192-13-serienbestellung-faellig-dunkel.png` | Dunkel, fällig erzeugt | „Bestellung aus Serie erzeugt“, Nächste 29.01.2027, Letzte Bestellung **BE-2026-0004** |
| `r192-14-serienbestellung-pausiert-dunkel.png` | Dunkel, pausiert | Badge **Pausiert**, **Fortsetzen** |
| `r192-15-serienbestellung-fortgesetzt-dunkel.png` | Dunkel, fortgesetzt | Badge **Aktiv** |
| `r192-16-serienbestellung-loeschen-dunkel.png` | Dunkel, Löschdialog | Rückfrage „Serie löschen?“ |
| `r192-17-serienbestellung-geloescht-dunkel.png` | Dunkel, gelöscht | „Serie gelöscht“, Leerzustand |
| `r192-18-serienbestellung-bestellungen-bleiben-dunkel.png` | Dunkel, Bestellliste | **Entwurf (4)**: Vorlage und erzeugte Bestellungen bleiben nach dem Löschen erhalten |

## Teil 2 — Galerie im Web-Build

Ursache: „Zur Galerie“ setzte im Web-Host nur ein Flag, aber der Web-Host hatte keinen Galerie-Zustand und zeichnete weiter den Desktop (leer). Behebung in `crates/web/src/lib.rs`: eigener `GalleryState` (Demo-Store), der bei „Zur Galerie“ geöffnet und in `update` vor dem Desktop gezeichnet wird; „Desktop öffnen“ schließt die Galerie und zeigt wieder den echten Desktop. Der Galerie-Zustand wird bei „Desktop öffnen“ oder „Anmelden“ verworfen.

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r192-19-galerie-dunkel.png` | Dunkel, Galerie | Echte Komponentengalerie mit Onboarding-Overlay (per „Überspringen“ geschlossen) |
| `r192-20-galerie-desktop-dunkel.png` | Dunkel, zurück | „Desktop öffnen“ führt zurück zum Desktop |
| `r192-21-galerie-hell.png` | Hell, Galerie | Galerie hell erreichbar |
| `r192-22-galerie-desktop-hell.png` | Hell, zurück | „Desktop öffnen“ führt zurück zum Desktop |

Pfad: Strg+K → „Galerie“ tippen → Treffer → „Überspringen“ → „Desktop öffnen“.

## Teil 3 — Leerzustände Studio und Benutzer

Frisches Konto „Leer Nutzer“ ohne Firmendaten und ohne weitere Benutzer.

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r192-23-studio-leer-hell.png` | Hell, Studio leer | „SOCDOF Studio“ zeigt den Leerzustand ohne Briefkopf mit Aktion **Beispieldaten laden** |
| `r192-24-studio-leer-dunkel.png` | Dunkel, Studio leer | Gleicher Leerzustand dunkel |
| `r192-25-benutzer-leer-hell.png` | Hell, Benutzer leer | Benutzerliste mit Filter `xyz`: **Keine Benutzer gefunden**, Aktion **Filter zurücksetzen** |
| `r192-26-benutzer-leer-dunkel.png` | Dunkel, Benutzer leer | Gleicher Leerzustand dunkel |

Studio wurde über Strg+K („Studio“ → „SOCDOF Studio öffnen“) geöffnet. Die Benutzeransicht wurde über den lokalen Vorschau-Haken `window.__socdofPreview = { app: 'users' }` desselben Web-Builds geöffnet, weil der Web-Host den „Öffnen“-Knopf der App-Store-Karte noch nicht auswertet (`AppStoreState::open_request` wird nur von der Galerie, nicht vom Web-Host verarbeitet); das ist als offener Punkt notiert.

## Teil 4 — Neue Funktion: Serienangebote (Rechnungen → Angebote)

Vorlage-Angebote im Web-Build erstellt: Angebote → **Neues Angebot** → Muster GmbH, Position „Wartungspaket“, Menge 1, Einzelpreis 50 → Speichern. Ergebnis **ANG/2026/0001**, Muster GmbH, **59,50 €** brutto, Entwurf (im hellen Durchlauf kam **ANG/2026/0002** als weitere Vorlage dazu).

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r192-36-serienangebot-leer-hell.png` | Hell, **Serienangebote**, leer | Toolbar **Angebote**, **Fällige erzeugen**, **Neue Serie**; Leerzustand **Noch keine Serienangebote** mit **Erste Serie anlegen** |
| `r192-37-serienangebot-dialog-hell.png` | Hell, Dialog **Neue Serie** | Vorlage-Angebot **ANG/2026/0002 · Muster GmbH · 59,50 €**, Bezeichnung, Datum 29.12.2026, Intervalle |
| `r192-38-serienangebot-aktiv-hell.png` | Hell, angelegt | „Serie angelegt“, Karte **Serie ANG/2026/0002** / Muster GmbH, **59,50 €**, **Aktiv**, Monatlich, Nächste 29.12.2026 |
| `r192-39-serienangebot-faellig-hell.png` | Hell, **Fällige erzeugen** | „Angebot aus Serie erzeugt“, Nächste Ausführung **29.01.2027**, Letztes Angebot **ANG/2026/0003** |
| `r192-40-serienangebot-pausiert-hell.png` | Hell, **Pausieren** | „Serie gespeichert“, Badge **Pausiert**, Knopf **Fortsetzen** |
| `r192-41-serienangebot-fortgesetzt-hell.png` | Hell, **Fortsetzen** | Badge **Aktiv** |
| `r192-42-serienangebot-loeschen-hell.png` | Hell, **Löschen** | Rückfrage „Serie löschen?“ mit Hinweis, dass erzeugte Angebote bleiben |
| `r192-43-serienangebot-geloescht-hell.png` | Hell, gelöscht | „Serie gelöscht“, Leerzustand **Erste Serie anlegen** |
| `r192-44-serienangebote-angebote-bleiben-hell.png` | Hell, Angebotsliste | **ANGEBOTE (3 EINTRÄGE)**: beide Vorlagen und das erzeugte **ANG/2026/0003** bleiben erhalten |
| `r192-27-serienangebot-leer-dunkel.png` | Dunkel, leer | Leerzustand dunkel |
| `r192-28-serienangebot-dialog-dunkel.png` | Dunkel, Dialog | Vorlage-Angebot **ANG/2026/0001 · Muster GmbH · 59,50 €** |
| `r192-29-serienangebot-aktiv-dunkel.png` | Dunkel, angelegt | „Serie angelegt“, Karte **Aktiv** |
| `r192-32-serienangebot-faellig-dunkel.png` | Dunkel, fällig erzeugt | „Angebot aus Serie erzeugt“, Nächste 29.01.2027, Letztes Angebot **ANG/2026/0002** |
| `r192-30-serienangebot-pausiert-dunkel.png` | Dunkel, pausiert | Badge **Pausiert**, **Fortsetzen** |
| `r192-31-serienangebot-fortgesetzt-dunkel.png` | Dunkel, fortgesetzt | Badge **Aktiv** |
| `r192-33-serienangebot-loeschen-dunkel.png` | Dunkel, Löschdialog | Rückfrage „Serie löschen?“ |
| `r192-34-serienangebot-geloescht-dunkel.png` | Dunkel, gelöscht | „Serie gelöscht“, Leerzustand |
| `r192-35-serienangebote-angebote-bleiben-dunkel.png` | Dunkel, Angebotsliste | **ANGEBOTE (2 EINTRÄGE)**: Vorlage und erzeugtes Angebot bleiben erhalten |

## Konsole

0 JS-Ausnahmen (`pageerror`: 0, `console.error`: 0) über alle Läufe in Einkauf, Galerie, Studio, Benutzer und Rechnungen/Angebote.

## Prüfungen

- `cargo fmt --all -- --check`: grün
- Clippy `socdof-core`, `socdof-ui`, `socdof-app`, `socdof-cli` mit `--all-targets -D warnings` und `socdof-web` (wasm32) mit `-D warnings`: grün
- `cargo test -p socdof-core`: grün (alle Test-Binaries, inkl. neuer Serienangebots-Tests)
- `cargo test -p socdof-ui --lib`: 662 grün (inkl. neuem Serienangebots-Test)
- `cargo test -p socdof-ui --test visual`: 2/2 grün, Goldens unverändert
- `cd crates/web && trunk build --release`: grün
- `node freebuff-status/render.mjs`: Statusfenster aktualisiert

## Offen

- Native Sichtprüfung der neuen Dialoge (Serienangebote) bleibt offen.
- Der „Öffnen“-Knopf einer App-Store-Karte wirkt im Web-Host noch nicht (`open_request` wird dort nicht verarbeitet); die Benutzeransicht wurde deshalb über den Vorschau-Haken geöffnet.
