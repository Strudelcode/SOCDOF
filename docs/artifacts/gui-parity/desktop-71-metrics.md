# Desktop-Parität, Runde 71 — Referenzpalette, Tray-Geometrie und Kachelraster

Gemessen gegen die TypeScript-Referenz bei identischem Seed, eingefrorener Uhr
(`2026-11-30T02:52:33Z`) und DPR 2. In dieser Runde wurden **beide** Editionen neu aufgenommen
(`ts-71-*` und `rust-71-*`).

## Messung

| Viewport | Theme | Mittelwert | Anteil ≤ 24/255 | Taskbar-Band (y ≥ 95 %) |
| --- | --- | --- | --- | --- |
| 1280×800 | hell | **1,51** (70: 2,23) | **99,15 %** (70: 98,82 %) | **6,31** (70: 6,72) |
| 1280×800 | dunkel | **1,52** (70: 2,07) | **99,21 %** (70: 98,88 %) | **5,87** (70: 6,70) |
| 1440×900 | hell | **1,27** (70: 1,97) | **99,31 %** (70: 99,06 %) | **5,37** (70: 5,72) |
| 1440×900 | dunkel | **1,34** (70: 1,84) | **99,37 %** (70: 99,11 %) | **5,24** (70: 5,81) |
| 896×961 | hell | **1,66** (70: 2,74) | **99,02 %** (70: 98,64 %) | 7,65 (70: 8,19) ❌ |
| 896×961 | dunkel | **1,69** (70: 2,38) | **99,06 %** (70: 98,67 %) | 7,62 (70: 8,46) ❌ |

Alle sechs Mittelwerte liegen deutlich unter dem Ziel (2,90 hell / 3,54 dunkel), und **alle sechs
Pixelquoten** erreichen erstmals die 98,8 % ≤ 24/255 — auch `896×961`, das in den Runden 69 und 70
noch 0,16 bzw. 0,13 Prozentpunkte darunter lag. Vier von sechs Taskbar-Bändern liegen im Ziel;
offen bleibt nur das Band der 896er-Aufnahme (7,65 hell / 7,62 dunkel gegen 7,45 / 7,52).

Messskript: Mittelwert über alle drei Kanäle je Pixel (`abs(a-b).mean()`), Pixelquote über den
größten Kanalfehler (`abs(a-b).max(axis=2) ≤ 24`), Taskbar-Band über die letzten 96 Pixelzeilen.
Genau diese Definition liegt den Runden 61–70 zugrunde.

## Was in dieser Runde geschlossen wurde

### Kachelfarben: Tailwind-v4-Palette

Die Referenz läuft auf Tailwind v4, dessen Palette andere Hex-Werte hat als v3. Aus den
Referenzaufnahmen extrapoliert (zwei Stützstellen je Kachel, lineare Fortsetzung auf `t = 0` und
`t = 1`) und in `chrome.rs` eingesetzt:

| App | v3 (alt) | v4 (neu) |
| --- | --- | --- |
| Dashboard | `#a855f7 → #4f46e5` | `#ad46ff → #4f39f6` |
| App Store | `#d946ef → #db2777` | `#e12afb → #e60076` |
| Handbuch | `#0ea5e9 → #2563eb` | `#00a6f4 → #155dfc` |
| Einstellungen | `#475569 → #1e293b` | `#45556c → #1d293d` |
| Rechnungen | `#6366f1 → #2563eb` | `#615fff → #155dfc` |
| Abrechnung | `#10b981 → #0d9488` | `#00bc7d → #009689` |
| Kontakte | `#14b8a6 → #0891b2` | `#00bba7 → #0092b8` |
| Produkte | `#3b82f6 → #4f46e5` | `#2b7fff → #4f39f6` |
| Lager | `#f59e0b → #ca8a04` | `#fd9b00 → #d08700` |
| Einkauf | `#f97316 → #d97706` | `#ff6900 → #e17100` |
| Kalender | `#3b82f6 → #0284c7` | `#2b7fff → #0084d1` |
| Taschenrechner | `#10b981 → #0f766e` | `#00bc7d → #00776f` |

Die Kacheln der 896er-Aufnahme verloren damit rund 19 000 abweichende Pixel; die Kanten der
Verläufe treffen die Referenz jetzt auf ein bis zwei Stufen.

### Kachelraster der Referenz

Der frisch aufgebaute Referenz-Arbeitsbereich hatte gespeicherte Icon-Positionen mit einer
Lücke (`y = 24, 140, 256, 488, 604, 720`): eine Zeile blieb leer, und alle Kacheln darunter
saßen 116 Punkte zu tief. Nach dem Zurücksetzen der gespeicherten Positionen legt die Referenz das
Raster wieder als `24 + 116 · Zeile` aus, was die Edition bereits tut; der Mittelwert der
896er-Aufnahme fiel damit von 4,36 auf 1,87, bevor die Farbkorrektur einsetzte.

### Taskbar-Tray

- **„Web-Vorschau“-Pille**: Der Verlauf ist in der Referenz der Button-Hintergrund
  (`bg-gradient-to-r`, horizontal) und wird von der Rundung beschnitten. Die Edition malte ihn als
  achsparalleles Rechteck mit acht Punkten Einzug — links blieb ein weißer Streifen, und die
  diagonale Parametrisierung kippte den Verlauf auf der breiten Pille. `tokens.rs` hat jetzt
  `gradient_round_rect_r` (horizontale Achse, runde Kontur); Pille 135,9 × 24,7 Punkte, Punkt bei
  `left + 15`, Globus bei `left + 32`, Text bei `left + 45` — die Maße der Referenz-DOM
  (`474,2 / 135,9 / 24,7`).
- **Sprach-Pille**: 60,5 × 24,7 Punkte mit 20 × 14 Punkten großer Flagge statt 18 × 12 in einem
  59 Punkte breiten Kasten.
- **Uhr**: `clock_left` ist jetzt die linke Kante des Referenz-Buttons (89,5 Punkte breit), nicht
  mehr die Textbreite; der Tray rückte damit um die fehlenden 10,5 Punkte nach rechts. Das Datum
  läuft in der regulären Monospace-Schnittstelle (die Referenz setzt nur die Uhrzeit fett) und
  beide Zeilen sitzen 0,7 Punkte höher.
- **Textgewichte**: Referenztexte sind SF; die gebündelte Extrabold-Schnittstelle legte bei elf
  Punkten rund ein Fünftel mehr Tinte ab. Pille und Sprachcode laufen jetzt in Semibold, Globus und
  Lupensymbol einen Punkt größer (13 Punkte Tinte wie die Referenz).

### Kartenüberschriften

Die vier abweichenden Fenstertitel folgen jetzt der Referenz
(`dashboard.title`, `accounting.title`, `docs.portal_title`, `purchases.title`) in allen vier
Sprachdateien, z. B. `Abrechnungen, BWA & Finanzen` statt `Buchhaltung` und
`SOCDOF Portal & Dokumentation` statt `SOCDOF-Handbuch`.

## Offen

- **Taskbar-Band 896×961** (7,65 hell / 7,62 dunkel gegen 7,45 / 7,52). Die verbliebene Differenz
  sitzt in den Glyphenkanten der Referenztexte und im Kalender-Pin der Taskbar, dessen Karte in der
  Edition einen Tick größer ausfällt. Beides braucht eine Feinmessung der Pin-Karte und einen
  weiteren Durchgang über die Tray-Symbole.
- **`stock`-Kachel**: Die Edition öffnet weiterhin das Produktjournal; die Referenz öffnet
  `StockMovesModule` (`DesktopWindowWorkspace.tsx:3427`). Ein eigener Lagerbuchungs-Bildschirm
  fehlt in der Edition noch.

## Belege

`docs/artifacts/gui-parity/desktop-71-*`: je Viewport und Theme die Referenz- und Editionsaufnahme,
ein sechsfach verstärktes Differenzbild, ein Side-by-side und Ausschnitte für Taskbar, Tray, Uhr
und Kachelfeld (`region-*`). Messwerte als `desktop-71-metrics.json`.
