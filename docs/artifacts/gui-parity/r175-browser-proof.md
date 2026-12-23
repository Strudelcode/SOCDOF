# Runde 175 — Globale Befehlspalette mit Datensuche und Datensatzsprung (hell/dunkel)

Aufgenommen mit `trunk build --release` (Web-Host) in Chromium 1440 × 900, Oberfläche Deutsch
(`socdof_language=de`), Fixture `/tmp/r173-data.sqlite` (Kopie außerhalb des Repos, mit zwei
Angeboten `ANG/2026/0001`/`ANG/2026/0002`, Rechnungen, Kontakten, Artikeln und Fahrten; keine
Projekte in der Fixture). Die Palette wurde mit `Strg+K` geöffnet, die Datensatzsuche über
Angebotsnummer getestet; der Suchknopf ist in den Fenstertitelbars links neben Minimieren sichtbar.

## Belege

| Motiv | Hell | Dunkel |
|---|---|---|
| Palette mit Treffern für `ANG`: Datenblock zuerst, `ANG/2026/0001` als exakte Nummer oben, Typ-Chip „Angebot“ und Zusatzinfo `Einkauf Nordlicht · 865,73 · Entwurf` (zweiter Treffer `ANG/2026/0002` mit `0,00 · Entwurf`), danach Apps/Aktionen mit Hervorhebung | `r175-palette-hits-light.png` | `r175-palette-hits-dark.png` |
| Tastaturauswahl: `Pfeil unten` setzt die Auswahl auf `ANG/2026/0002` (blauer Balken), Fokus bleibt in der Palette | `r175-palette-keyboard-light.png` | `r175-palette-keyboard-dark.png` |
| Leerer Zustand: `zzzz` zeigt „Keine Ergebnisse für „zzzz““ mit Vorschlag („Versuche es mit einer Nummer, einem Namen oder öffne einen Befehl mit Enter.“) | `r175-palette-empty-light.png` | `r175-palette-empty-dark.png` |
| Sprung in den Datensatz: `ANG/2026/0001` + Enter öffnet direkt das Rechnungsmodul mit dem Angebot `ANG/2026/0001` im Bearbeiten-Dialog; dahinter die Angebotsliste, oben die Fenstertitelbar mit Suchknopf | `r175-record-jump-light.png` | `r175-record-jump-dark.png` |
| Zusatzbeleg: exakte Nummer `ANG/2026/0001` vor dem Öffnen (nur der eine Treffer, Typ-Chip und Zusatzinfo) | `r175-record-search-light.png` | `r175-record-search-dark.png` |

## Was geprüft wurde

- `cargo fmt --all -- --check`, Clippy `-D warnings` für Core, UI, CLI, App und Web (wasm),
  `cargo test -p socdof-ui --lib` (629 UI-Tests grün, 381,93 s), `trunk build --release`.
- Neue Tests: `palette_searches_offers_trips_and_projects_with_relevance` (alle sechs Typen,
  Typ-Chips, Zusatzinfos, Trefferaktion `OpenRecord`),
  `palette_ranks_exact_number_before_name_prefix_before_substring` (Relevanz),
  `palette_keyboard_navigation_opens_the_selected_record` (Pfeil/Enter öffnet den zweiten
  Treffer), `palette_records_open_their_exact_dataset_in_the_module` (Sprung in Kontakt,
  Rechnung, Angebot, Artikel, Fahrt und Projekt). Bestehende Palette-Tests prüfen jetzt
  `OpenRecord`, Ein-Zeichen-Suche, Vorschläge bei leerer Eingabe und leere Trefferliste.
- Keine Tests warten auf Zwischenbilder: `theme::headless_context` setzt Reduced Motion, die
  Palette endet dort im selben Frame; die Ausblendung nutzt `appear`/`begin_exit`/`exit_remaining`
  aus Runde 173/174 (0,18 s, Fade und 8 px Versatz). Der bestehende Dialog-Schließzustand und die
  Scrim-IDs aus Runde 172/174 bleiben unverändert.
- Texte in de/en/fr/es: 9 neue Keys (`palette_no_results_hint`, `palette_stock`,
  `palette_type_contact/invoice/offer/product/project/trip`, `titlebar_search`), Katalog 3.952.

## Offen

- Sichtprüfung am echten Fenster (Hardware-Beschleunigung, echte Strg+K/Cmd+K-Eingabe, native
  Modultitelbar) und die Fixture mit Projekten (Projektsprung ist durch den Unit-/Integrationstest
  belegt, nicht durch ein Bild); die Belege stammen aus dem Web-Host.
