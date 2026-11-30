# Desktop-Parität, Runde 70 — Wandbild als Wurzelursache

Gemessen gegen die TypeScript-Referenz bei identischem Seed, eingefrorener Uhr
(`2026-11-30T02:52:33Z`) und DPR 2. Die Referenzaufnahmen sind gegenüber Runde 69 unverändert
und werden für die Belege als `ts-70-*` mitgeführt; neu aufgenommen wurde in dieser Runde nur
die Rust-Edition (`rust-70-*`).

## Messung

| Viewport | Theme | Mittelwert | Anteil ≤ 24/255 | Taskbar-Band (y ≥ 95 %) |
| --- | --- | --- | --- | --- |
| 1280×800 | hell | **2,23** (69: 2,38) | **98,82 %** | 6,72 (69: 7,45) |
| 1280×800 | dunkel | **2,07** (69: 2,58) | **98,88 %** | 6,70 (69: 7,52) |
| 1440×900 | hell | **1,97** (69: 2,04) | **99,06 %** | 5,72 (69: 5,83) |
| 1440×900 | dunkel | **1,84** (69: 2,23) | **99,11 %** | 5,81 (69: 5,98) |
| 896×961 | hell | **2,74** (69: 2,93) | 98,64 % | 8,19 (69: 8,21) |
| 896×961 | dunkel | **2,38** (69: 3,03) | 98,67 % | 8,46 (69: 8,57) |

Alle sechs Mittelwerte liegen jetzt unter dem Ziel (2,90 hell / 3,54 dunkel); vier von sechs
Messungen erfüllen zusätzlich die Pixelquote von 98,8 % ≤ 24/255. `896×961` bleibt in beiden
Themes 0,16 bzw. 0,13 Prozentpunkte darunter.

Messskript: Mittelwert über alle drei Kanäle je Pixel (`abs(a-b).mean()`), Pixelquote über den
größten Kanalfehler (`abs(a-b).max(axis=2) ≤ 24`). Genau diese Definition liegt den Runden 61–69
zugrunde.

## Was in dieser Runde geschlossen wurde

Das Wandbild war die größte einzelne Fehlerquelle (73 % des Restfehlers in der 896er-Aufnahme);
drei Abweichungen zur CSS-Vorlage (`DesktopWindowWorkspace.tsx:2536–2578`) sind behoben:

- **Fläche**: Die Referenz legt das Wandbild als `absolute inset-0` über den ganzen
  `h-screen`-Desktop, die Taskbar steht darüber. Die Edition malte es nur in die Arbeitsfläche
  (`work_area`, Höhe − Taskbar), wodurch beide Scheiben um ein Viertel bzw. ein Drittel der
  Taskbar-Höhe nach oben wanderten und der Streifen hinter der Taskbar auf der Panel-Farbe blieb.
  `desktop.rs` übergibt jetzt `screen` statt `area`.
- **Weichzeichner**: `filter: blur(64px)` ist ein Gauß mit Standardabweichung 64 Punkten; die
  Scheibe behält ihre volle Farbe innen und folgt `½·erfc((d − r) / (σ·√2))` am Rand. Vorher lief
  ein Smoothstep-Band über zwei Blur-Radien, das die Kurve zu den Bandrändern hin verbog und einen
  messbaren Ring von wenigen Stufen im Umgebungslicht hinterließ. `disc_falloff` nutzt jetzt die
  Fehlerfunktion (A&S 7.1.26).
- **Zweite Scheibe**: Sie nimmt `--accent-hover` (`#4338ca`) statt der Basisfarbe, und die
  Opazitäten folgen der Vorlage je Theme: 25 % / 20 % (hell) und 20 % / 15 % (dunkel) ohne den
  bisherigen Wash-Faktor.

Wirkung im Wandbildbereich (Modell gegen Referenz, hell): 2,08 → 0,78 Stufen mittlerer Fehler;
die Zeilenbänder der Aufnahme verlieren zwischen 0,4 und 1,2 Stufen, die mittleren Bänder
(300–540 CSS) am deutlichsten.

## Belege je Viewport/Theme

- `ts-70-desktop-<viewport>-<theme>.png` — Referenzaufnahme
- `rust-70-desktop-<viewport>-<theme>.png` — Rust-Aufnahme dieser Runde
- `desktop-70-side-by-side-<viewport>-<theme>.png` — Referenz links, Rust rechts (halbe Auflösung)
- `desktop-70-diff-<viewport>-<theme>.png` — Differenz, ×6 verstärkt
- `desktop-70-region-{icons,taskbar,tray,clock}-<viewport>-<theme>.png` — Ausschnitte, Referenz oben
- `desktop-70-metrics.json` — Messwerte als Daten

## Offen (gemessen, nicht behauptet)

- `896×961` bleibt 0,13–0,16 Prozentpunkte unter der Pixelquote von 98,8 % (Mittelwert jetzt im
  Ziel). Ursache sind die Textkanten der zwölf Kachelunterschriften und der Uhr.
- Das Taskbar-Band von `896×961` liegt mit 8,19 / 8,46 über dem Ziel 7,45 / 7,52; bei 1280×800 und
  1440×900 ist es erreicht.
