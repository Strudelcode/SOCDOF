# Runde 174 — Schließzustand für Dialoge und Picker, animierte Toasts (hell/dunkel)

Die Dialog-Belege wurden mit `trunk build --release` (Web-Host) in Chromium 1440 × 900
aufgenommen, Oberfläche Deutsch, Fixture `/tmp/r173-data.sqlite` (Kopie außerhalb des Repos, mit
`reports` in `app_store_activation` und `desktop_pins`). Der Toast-Stapel kommt aus dem
Vorschau-Renderer der Komponentengalerie (`socdof-ui-preview`), weil die Toasts nur in der
Galerie gerendert werden und nicht im Web-Host.

## Belege

| Motiv | Hell | Dunkel |
|---|---|---|
| Angebotsvorschau offen (Rechnungen → Angebote → Vorschau `ANG/2026/0001`) | `r174-dialog-open-light.png` | `r174-dialog-open-dark.png` |
| Zwischenbild beim Ausblenden nach Klick auf „Schließen“: Karte halbtransparent, minimal nach unten versetzt, Scrim heller, Inhalt deaktiviert | `r174-dialog-closing-mid-light.png` | `r174-dialog-closing-mid-dark.png` |
| Nach dem Ausblenden: Dialog entfernt, Angebotsliste wieder sauber und bedienbar | `r174-dialog-closed-light.png` | `r174-dialog-closed-dark.png` |
| Reduced Motion (`prefers-reduced-motion: reduce`), direkt nach demselben Klick: Karte sofort weg, gleicher Endzustand | `r174-dialog-closing-reduced-light.png` | — |
| Toast-Stapel: drei Meldungen (Erfolg, Fehler, neutral), sauber übereinander ohne Überdeckung | `r174-toasts-light.png` | `r174-toasts-dark.png` |

Die Zwischenbilder zeigen die Ausblendung nicht in Echtzeit, sondern mit **verlangsamtem
Seitenuhrstand** (`performance.now` im Testbrowser nach dem Öffnen auf Faktor 0,008 gestreckt),
weil der softwaregerenderte Chromium hier pro Bildschirmfoto etwa 2,8 s braucht und die echte
Animation (0,18 s) sonst schon fertig wäre. An der App und an den Dauern wurde dafür nichts
geändert; für das Bild nach dem Ausblenden wurde die Uhr wieder auf normal gestellt. Das
Reduce-Bild wurde genauso mit gestreckter Uhr aufgenommen und zeigt trotzdem sofort den
geschlossenen Zustand.

## Was geprüft wurde

- `cargo fmt --all -- --check`, Clippy `-D warnings` für Core, UI, CLI, App und Web (wasm),
  `cargo test -p socdof-ui --lib` (625 UI-Tests grün), `trunk build --release`.
- Neue Tests: Exit-Takt (`motion::tests::exit_fades_out_then_finishes_and_never_restarts`,
  `reduced_motion_closes_an_exit_in_the_same_frame`), Dialog-Schließzustand
  (`a_closing_dialog_fades_and_locks_input_before_cleanup_and_reopens_usable`,
  `rapid_dialog_open_close_cycles_settle_without_hanging`), Toasts
  (`toast_stack_fades_expired_cards_before_removing_them`,
  `hovering_a_toast_pauses_its_auto_hide`,
  `clicking_a_toast_closes_it_and_reduced_motion_closes_at_once`).
- Bestehende Tests sehen über `theme::headless_context` (Reduced Motion) weiter sofort die
  Endzustände und warten nicht auf Zwischenbilder; der Scrim- und Klick-Schutz aus Runde 172
  bleibt erhalten (`a_reopened_foreground_dialog_takes_pointer_clicks_again` grün).

## Offen

- Sichtprüfung am echten Fenster (Hardware-Beschleunigung/60 fps), native Picker und der
  Toast-Stapel in der nativen Komponentengalerie sind nicht am Bildschirm begutachtet; die
  Belege stammen aus Web-Host und Vorschau-Renderer.
