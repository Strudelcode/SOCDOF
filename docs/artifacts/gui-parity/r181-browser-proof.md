# Runde 181 — Browser-Belege: leeres Lager, Startmenü-Footer, Avatar-Upload

Geprüft am 2026-12-25 im Release-Web-Build (`trunk build --release`, Port 3001) bei
1024 × 659 mit echten Mausklicks und Tastendrücken. Frisches Konto über die Einrichtung
angelegt (Deutsch, Dunkel, Akzent Teal, `Produkte` angehakt und zusätzlich über die
Desktop-Nadel des App Stores angeheftet). Zustand und Regionen kamen aus
`window.wasmBindings.socdof_parity()`. In den Läufen: **0 JS-Ausnahmen**.

## Avatar-Upload in der Einrichtung (Lücke aus Runde 180)

Im Browser hatte der Knopf „Bild hochladen“ im Kontoschritt bisher keinen Dateiwähler
(`pick_png()` lieferte ohne `dialogs`-Feature `None`). Jetzt erzeugt der Klick ein
verstecktes `<input type="file" data-picker="setup-avatar">`, liest die Datei per
`FileReader` als `ArrayBuffer` und übernimmt sie im nächsten Frame als Avatar.

| Schritt | Aktion | Beobachtung | Beleg |
|---|---|---|---|
| Upload hell | Kontoschritt, Klick „Bild hochladen“ | Verstecktes Datei-Eingabefeld wird angelegt; gewählte PNG-Datei (`wallpaper-dusk.png`) erscheint nach dem Einlesen als rundes Profilbild statt der Initialen, „Bild entfernen“ erscheint | `r181-avatar-setup-light.png` |
| Anmeldung dunkel | Konto erstellen, Seite neu laden | Anmeldebildschirm zeigt das gespeicherte Profilbild groß und in der Kontokachel unten links (aus `settings_service::user_avatar`); dunkel | `r181-avatar-signin-dark.png` |

Hinweis: Der Klick wurde echt ausgelöst; die Datei wurde über das erzeugte echte
Browser-Eingabefeld gesetzt (Playwright `setInputFiles`), weil Headless-Chromium den
Dateidialog nicht als `filechooser`-Event meldet. Der native `rfd`-Dialog bleibt dem
Desktop-Build vorbehalten.

## Leeres Lager ohne Artikel (Lücke aus Runde 180)

Frisches Konto ohne angelegte Produkte. `Lager` über die Palette (`Ctrl+K`, „Lager“,
Pfeil runter, Enter) geöffnet, den direkt geöffneten Buchungsdialog mit „Abbrechen“
geschlossen.

| Schritt | Aktion | Beobachtung hell | Beobachtung dunkel | Beleg |
|---|---|---|---|---|
| Bestände leer | Lager öffnen | Karte „Bestände (0)“ mit Leerzustand „Noch keine Artikel im Lager.“ | gleich | `r181-stock-empty-light.png`, `r181-stock-empty-dark.png` |
| Journal leer | innerhalb des Moduls nach unten scrollen | Karte „Lagerbewegungen“ mit Leerzustand „Noch keine Lagerbewegungen“, keine Zeilen | gleich | `r181-stock-empty-journal-light.png`, `r181-stock-empty-journal-dark.png` |

Das Thema wurde über den Taskbar-Knopf umgeschaltet; Zustand `theme` wechselte
zwischen `light` und `dark`.

## Startmenü-Footer mit Tab und Enter (Lücke aus Runde 180)

Geprüft mit dem korrigierten Build. Tab-Reihenfolge ab Suchfeld: acht Kacheln
(1–8), Download-Karte (9), vier Chips (10–13), Footer in Zeichenreihenfolge
**Power (14) → Theme (15) → Vollbild (16)**.

Beim ersten Browserlauf fiel ein echter Fehler auf: Enter auf dem fokussierten
Footer-Knopf startete die erste App (`Einstellungen`), weil der globale
Enter-Handler der App-Suche den Tastendruck abfing. Der Handler läuft jetzt nur noch,
solange das Suchfeld selbst fokussiert ist; der neue UI-Test
`start_menu_footer_buttons_work_with_tab_and_enter` deckt alle drei Knöpfe ab.

| Schritt | Aktion | Beobachtung | Beleg |
|---|---|---|---|
| Power hell | Startmenü, 14× Tab | Fokusrahmen um den Power-Knopf | `r181-start-footer-power-light.png` |
| Power Enter | Enter | Energie-Flyout öffnet mit „Sperren“, „Abmelden“, „Beenden“; Escape schließt das Menü | `r181-start-footer-power-flyout-light.png` |
| Theme hell | Startmenü neu öffnen, 15× Tab | Fokusrahmen um den Mond-Knopf | `r181-start-footer-theme-light.png` |
| Theme Enter | Enter | Thema wechselt hell → dunkel (`theme` = `dark`, Vorliebe gespeichert) | `r181-start-footer-theme-dark.png` |
| Vollbild dunkel | 16× Tab | Fokusrahmen um den Vollbild-Knopf | `r181-start-footer-fullscreen-dark.png` |
| Vollbild Enter | Enter | Browser wechselt in Vollbild (`document.fullscreenElement` = `HTML`, Leinwand 1024 × 768); Startmenü bleibt offen | `r181-start-footer-fullscreen-active-dark.png` |

## Ergebnis

- Leeres Lager ohne Artikel: Bestände- und Journal-Leerzustand sind im Web-Build hell
  und dunkel belegt.
- Startmenü-Footer: Power, Theme und Vollbild sind per Tab erreichbar, zeigen den
  Fokusrahmen und lösen mit Enter ihre Aktion aus; der Enter-Konflikt mit der App-Suche
  ist behoben und getestet.
- Avatar: Browser-Upload in der Einrichtung speichert das Profilbild am Konto und der
  Anmeldebildschirm zeigt es nach dem Neuladen.
- 0 JS-Ausnahmen; die Sichtprüfung am echten nativen Fenster bleibt offen.
