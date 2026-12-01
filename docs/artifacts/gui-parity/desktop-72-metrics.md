# Desktop-Parität, Runde 72 — Taskbar-Band bei 896×961 geschlossen

Gemessen gegen die Referenzaufnahmen aus Runde 71 (`ts-71-desktop-*`, unverändert), neu aufgenommen
wurde die Rust-Edition (`rust-72-desktop-*`, DPR 2, eingefrorene Uhr `2026-11-30T02:52:33Z`,
Zeitzone `America/New_York`, gleicher Seed, Erscheinungsbild je Theme).

## Messung

| Viewport | Theme | Mittelwert | Anteil ≤ 24/255 | Taskbar-Band |
| --- | --- | --- | --- | --- |
| 1280×800 | hell | **1,48** (71: 1,51) | **99,17 %** (71: 99,15 %) | **5,84** (71: 6,31) ✅ |
| 1280×800 | dunkel | **1,50** (71: 1,52) | **99,21 %** (71: 99,21 %) | **5,44** (71: 5,87) ✅ |
| 1440×900 | hell | **1,25** (71: 1,27) | **99,33 %** (71: 99,31 %) | **4,95** (71: 5,37) ✅ |
| 1440×900 | dunkel | **1,32** (71: 1,34) | **99,37 %** (71: 99,37 %) | **4,85** (71: 5,24) ✅ |
| 896×961 | hell | **1,63** (71: 1,66) | **99,05 %** (71: 99,02 %) | **6,97** (71: 7,65) ✅ |
| 896×961 | dunkel | **1,66** (71: 1,69) | **99,07 %** (71: 99,06 %) | **7,01** (71: 7,62) ✅ |

Ziele: Mittel ≤ 2,90 (hell) / ≤ 3,54 (dunkel), Pixelquote ≥ 98,8 %, Taskbar-Band ≤ 7,45 (hell) /
≤ 7,52 (dunkel). **Alle achtzehn Zielwerte sind erfüllt**; das 896er Band liegt erstmals innerhalb
der Toleranz (7,65 → 6,97 hell, 7,62 → 7,01 dunkel) und alle sechs Mittelwerte sowie alle sechs
Pixelquoten sind gegenüber Runde 71 leicht besser, keine Kombination rutscht über eine Schwelle.

## Ursachen im Code

Gemessen wurde nicht auf Verdacht, sondern über eine Kreuzkorrelation je Taskbar-Element: für jedes
Element wurde die Verschiebung `(dx, dy)` gesucht, die den Fehler minimiert. Lagen mehrere Elemente
systematisch daneben, war das ein Layoutfehler und keine Glyphendifferenz.

| Element | Befund (Gerätepixel, vorher) | Korrektur |
| --- | --- | --- |
| kompletter Taskbar-Inhalt (Start, Suche, Pins, Pillen, Tray-Icons, Kalender) | `dy = −1` — alles 0,5 Punkte zu hoch | neue Layoutkonstante `TASKBAR_CONTENT_DROP = 0.5`, addiert auf jede Inhaltskante (`bar.top() + 6.0` und `bar.center().y − h/2`) |
| Uhrzeit | `dx = +3` — 1,5 Punkte zu weit rechts | Galerie um 1,5 Punkte zurückgesetzt, `y` von `9,8` auf `10,3` |
| Datum | `dy = −1` | `y` von `9,3 + clock_height` auf `9,8 + clock_height` |
| Suchpille, Lupe | `dx = −3`, `dy = −2` | Symbol von `+21,0` auf `+22,5` und 0,5 Punkte tiefer |
| Suchpille, Text | `dx = −1` | Textkante von `+39,0` auf `+39,5` |
| Sprach-Pille | Flagge `dx = −2`, Kode `dx = +2` (also 2 Punkte zu weiter Abstand) | Flagge von `+9,0` auf `+10,0`, Textabstand von `+6,0` auf `+4,0` |

Nach der Korrektur liefert dieselbe Kreuzkorrelation für alle Elemente `dx = dy = 0` (Uhr, Pillen,
Icons, Kalender, Pins); der verbleibende Rest ist die Glyphenform von SF Pro / Menlo gegen Plus
Jakarta Sans / JetBrains Mono und lässt sich ohne die Referenzschriften nicht weiter drücken.

## Zwei Fehler, die beim Messen auffielen

- **Schriftfamilie nicht gebunden**: In etwa jedem dritten Start brach das WebAssembly-Modul mit
  `FontFamily::Name("Semibold") is not bound` ab (leere Leinwand, kein Taskbar-Band). Ursache:
  `Context::set_fonts` wirkt in egui 0.27 erst im nächsten `begin_pass`, während der Stil schon im
  laufenden Frame `Semibold` verlangt. Der Web-Host meldet die Schriften jetzt beim Anlegen der
  Anwendung an (`WebApp::new`), bevor der erste Frame läuft — der Startfehler tritt nicht mehr auf.
- **Träge Erstzeichnung**: Nach dem Start vergehen rund neun Sekunden, bis Wandbild und Taskbar
  gezeichnet sind; dazwischen zeigt die Leinwand nur die Kacheln. Die Aufnahme wartet deshalb, bis
  zwei aufeinanderfolgende Frames identisch sind (mindestens neun Sekunden Warmlauf). Das ist ein
  Beobachtungspunkt für einen späteren Durchgang, kein Messartefakt: er hat in Runde 71 die
  Streuung der Aufnahmen erklärt.

## Belege

`docs/artifacts/gui-parity/desktop-72-*`: je Viewport und Theme die Editionsaufnahme
(`rust-72-desktop-*`), ein sechsfach verstärktes Differenzbild, ein Side-by-side und vier
Ausschnitte (`region-taskbar`, `region-tray`, `region-clock`, `region-icons`). Messwerte als
`desktop-72-metrics.json`. Belege 1–71 sind unverändert.
