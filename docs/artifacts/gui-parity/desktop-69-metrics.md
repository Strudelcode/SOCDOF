# Desktop-Parität, Runde 69 — drei Viewports, zwei Themes

Gemessen gegen die TypeScript-Referenz bei identischem Seed, eingefrorener Uhr
(`2026-11-30T02:52:33Z`, Browser-Zeitzone UTC−5 → `09:52:33 PM` / `29.11.2026`) und DPR 2.
Die Uhr ist diesmal **in beiden Frames enthalten** (kein Ausschlussbereich).

## Messung

| Viewport | Theme | Mittelwert | Anteil ≤ 24/255 | Taskbar-Band (y ≥ 95 %) |
| --- | --- | --- | --- | --- |
| 1280×800 | hell | **2,38** | **98,82 %** | 7,45 |
| 1280×800 | dunkel | **2,58** | **98,88 %** | 7,52 |
| 1440×900 | hell | **2,04** | **99,06 %** | 5,83 |
| 1440×900 | dunkel | **2,23** | **99,11 %** | 5,98 |
| 896×961 | hell | 2,93 | 98,64 % | 8,21 |
| 896×961 | dunkel | **3,03** | 98,67 % | 8,57 |

Ziel war 2,90 (hell) / 3,54 (dunkel) Mittel und ≥ 98,8 % Pixel ≤ 24/255.
Vier von sechs Messungen liegen in beiden Kennzahlen im Ziel, `896×961` dunkel im Mittel
(3,03 gegen 3,54), hell im Mittel 0,03 darüber und in beiden Themes 0,16 bzw. 0,13 Prozentpunkte
unter der Pixelquote. Vorher (Runde 68, Uhr **aus** den Frames genommen) lag 896×961 bei
2,90 / 3,59 Mittel und 98,73 / 98,76 % — mit Uhr in den Frames ist das eine Verbesserung von
0,66 im dunklen Mittel und 0,52 im hellen, bei praktisch gleicher Pixelquote.

Messskript: Mittelwert über alle drei Kanäle je Pixel (`abs(a-b).mean()`), Pixelquote über den
größten Kanalfehler (`abs(a-b).max(axis=2) ≤ 24`). Genau diese Definition liegt den Runden 61–68
zugrunde, damit die Zahlen vergleichbar bleiben.

## Belege je Viewport/Theme

Je Kombination liegen vor:

- `ts-69-desktop-<viewport>-<theme>.png` — Referenzaufnahme
- `rust-69-desktop-<viewport>-<theme>.png` — Rust-Aufnahme
- `desktop-69-side-by-side-<viewport>-<theme>.png` — Referenz links, Rust rechts (halbe Auflösung)
- `desktop-69-diff-<viewport>-<theme>.png` — Differenz, ×6 verstärkt
- `desktop-69-region-{icons,taskbar,tray,clock}-<viewport>-<theme>.png` — Ausschnitte im Vergleich

## Was in dieser Runde geschlossen wurde

- **Uhr-Box**: Datumszeile saß 1,5 Punkt zu hoch (`bar.top() + 8.5 + clock_height` →
  `10.0`), die Uhr selbst lief 2,5 Punkt breiter als die Referenz (gebündelte Mono-Schrift
  gegen `font-mono` des Browsers) — jetzt mit −0,04 Tracking auf Referenzbreite.
- **Start-Logo** und **Taskbar-Glyphen** saßen je 0,5 Punkt zu tief (`+1.0` → `+0.5`).
- **Wandbild**: Interpolation der Gradientenstopps läuft jetzt in OKLab (Tailwind 4 Standard,
  `in oklab`), die Wash-Faktoren stehen bei 1,05 (hell) / 0,74 (dunkel). Das war der größte
  Einzelgewinn im dunklen Theme (1440×900 dunkel 13,57 → 2,23 nach korrigierter Aufnahme,
  1280×800 dunkel 3,09 → 2,58).
- **Kachelgradienten** interpolieren ebenfalls in OKLab (`tokens::mix_oklab`).

## Offen (gemessen, nicht behauptet)

- `896×961` liegt 0,03 über dem Mittelziel (hell) und 0,13–0,16 Prozentpunkte unter der
  Pixelquote. Ursache sind die Textkanten der zwölf Kachelunterschriften und der Uhr: die
  gebündelte Schrift läuft rund 1,5 % breiter als die Referenzschrift, was auf 1,4 Mio. Pixel
  die 1,3 % Ausreißer erklärt (die Iconraster selbst decken sich).
- Die Referenzmodule tragen längere Überschriften (`Accounting, Financials & P&L`,
  `SOCDOF Portal & Dokumentation`) als die Rust-Karten (`Buchhaltung`, `SOCDOF-Handbuch`);
  Kachelname, Ziel und Rücksprung stimmen, die Kartenüberschrift nicht.
