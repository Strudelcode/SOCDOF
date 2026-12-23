# Runde 173 — Bewegung, Dialog-Animation, Zahlen und Diagramme (hell/dunkel)

Aufgenommen mit `trunk build --release` (Web-Host) in Chromium 1440 × 900, Oberfläche Deutsch.
Fixture: `/tmp/r173-data.sqlite` (Kopie von `/tmp/r171-data.sqlite`, zusätzlich mit dem Modul
`reports` in `app_store_activation` und `desktop_pins`, damit die Berichte-Kachel im Testbild
verfügbar ist). Die Fixture liegt nur außerhalb des Repos.

## Bewegungs-Set

Zentral in `crates/ui/src/motion.rs`: drei feste Dauern und eine Kurve, die überall verwendet
werden.

| Konstante | Wert | Verwendung |
|---|---|---|
| `DURATION_FAST` | 0,12 s | Hover-/Fokus-Übergänge (`HOVER_SECONDS`) |
| `DURATION_BASE` | 0,18 s | Dialoge und Picker (`DIALOG_SECONDS`), Ansichtswechsel (`VIEW_FADE_SECONDS`) |
| `DURATION_SLOW` | 0,24 s | Hochzählende Zahlen (`COUNT_SECONDS`), wachsende Balken (`CHART_SECONDS`) |
| `ease_out` / `ease_out_cubic` | `1 - (1 - t)^3` | gemeinsame Kurve für alle Animationen |

Dazu `motion::set_reduced` / `motion::reduced`, `appear` / `forget`, `appear_dialog` /
`forget_dialog`, `count_up` / `count_text` und `detect_system_reduced_motion`.

## Belege

Die Zwischenbilder zeigen die Einblendung nicht in Echtzeit, sondern mit **verlangsamtem
Seitenuhrstand** (`performance.now` im Testbrowser auf Faktor 0,008 gestreckt), weil der
softwaregerenderte Chromium hier pro Bildschirmfoto etwa 2,8 s braucht und die echte Animation
sonst schon fertig wäre. An der App und an den Dauern wurde dafür nichts geändert; die Uhr wurde
nur nach dem Zwischenbild wieder auf normal zurückgestellt und das fertige Bild ebenfalls
aufgenommen.

| Motiv | Hell | Dunkel |
|---|---|---|
| Angebotsvorschau mitten in der Einblendung: Karte halbtransparent, minimal nach unten versetzt, Scrim noch heller | `r173-dialog-mid-light.png` | `r173-dialog-mid-dark.png` |
| Angebotsvorschau fertig eingeblendet | `r173-dialog-settled-light.png` | `r173-dialog-settled-dark.png` |
| Berichte mitten in der Bewegung: Kennzahlen zählen noch (Brutto 148,99 € statt 1.071,00 €), Statusbalken „Entwurf“ bei etwa einem Viertel | `r173-reports-mid-light.png` | `r173-reports-mid-dark.png` |
| Berichte fertig: Brutto 1.071,00 €, Netto 900,00 €, Steuer 171,00 €, Balken voll | `r173-reports-settled-light.png` | `r173-reports-settled-dark.png` |
| Berichte mit `prefers-reduced-motion: reduce` (ebenfalls mit gestreckter Uhr aufgenommen): sofort Endwerte und voller Balken | `r173-reports-reduced-motion-light.png` | — |

Die Dialoge sind `Angebotsvorschau` (Rechnungen → Angebote → Vorschau bei `ANG/2026/0001`) und
werden über `modal_foreground` mit `motion::appear_dialog` (Fade + 10 px Hochschieben) gezeigt.
Die Berichte zeigen KPI-Karten über `motion::count_text` und die Statusbalken über
`motion::appear` + `components::animated_bar`; die Beschriftungen daneben zeigen von Anfang an
den Endwert.

## Bewegung reduzieren

- System: Linux prüft GNOME `enable-animations`, Windows `MinAnimate`, macOS `reduceMotion`;
  `SOCDOF_REDUCE_MOTION=1` überschreibt die Prüfung. Web liest `prefers-reduced-motion` einmal pro
  Sekunde.
- Einstellungen: neuer Schalter „Bewegung reduzieren“ im Darstellungs-Tab, gespeichert in
  `DisplayDraft.reduce_motion` (`native_display_settings_v1`), Texte `settings_display_reduce_motion`
  in de/en/fr/es, Katalog 3.943 Keys.
- Testkontexte (`theme::headless_context`) setzen `reduced = true`, damit Tests und Snapshots
  immer den Endzustand sehen und nicht auf Zwischenbilder warten.
- Der reduzierte Beleg oben zeigt: trotz gestreckter Uhr erscheinen Kennzahlen und Balken sofort
  fertig.

## Was geprüft wurde

- `cargo fmt --all -- --check`, Clippy `-D warnings` für Core, UI, CLI, App und Web (wasm),
  `cargo test -p socdof-ui --lib`, `trunk build --release` (618 UI-Tests grün, alle Prüfungen grün).
- Neue Tests: `motion::tests` (Dauern/Kurven, `appear`, `count_text`, `reduced`), 
  `settings::tests::reduce_motion_is_stored_and_loaded_with_display_settings`.
- Fokussierte UI-Tests für Dialoge, Angebotsvorschau, Kennzahlen, Berichte und Projekte.

## Offen / Abweichung

- **Ausblenden von Dialogen und Pickern:** Ein- und Ausblenden ist nur für das Einblenden umgesetzt
  (Fade + leichtes Hochschieben, Escape/Klicks funktionieren sofort). Beim Schließen verschwindet
  die Karte weiterhin sofort, weil die Aufrufer ihren Dialogzustand unmittelbar nach dem Schließen
  löschen und die Karte nicht bis zum Ende der Ausblendung weitergezeichnet wird. Ein späterer
  Nachtrag braucht einen generischen Schließzustand in den Aufrufern.
- Echte Hardwarebeschleunigung/60-fps-Sichtprüfung und das native Fenster wurden nicht begutachtet;
  die Belege stammen aus dem Web-Host im Software-Chromium.
