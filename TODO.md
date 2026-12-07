# Aufgaben

## Apps: Fenster, Inhalte und Handbuch

- [x] Modulfenster in der Referenzgröße (`app_window_rect`: 1140 × 750, mindestens 680 × 480,
      Rechner 380 × 560, zentriert mit 25-Punkt-Kaskade) statt 680 × 460 — App Store, Einstellungen,
      Dashboard, Kontakte und Kalender zeigen dadurch ihre echten zweispaltigen Layouts, Dashboard-Titel
      und Zeitraum-Chips passen wieder
- [x] Fensterrumpf auf sein Inhaltsrechteck beschnitten: ein höheres Modul malt seine letzten Karten
      nicht mehr über den Desktop unter dem Rahmen
- [x] Startmenü schließt beim Öffnen einer App (`StartMenuChoice::App`), wie in der Vorlage
- [x] Handbuch: 35 fehlende Katalogschlüssel (`docs_sec_*`, `docs_cat_*`) in de/en/fr/es ergänzt,
      Katalog 3.119 Keys, Regressionstest `every_manual_key_is_translated_in_all_four_languages`
- [x] Alle acht Startmenü-Kacheln mit echter Maus geöffnet, jeder Bildschirm als Bild, 0 Konsolenfehler
      (`target/probe-r101.mjs`), r99-Probe weiter grün; Belege `docs/artifacts/gui-parity/r101-*`
- [ ] Übrige Apps einzeln durchgehen und mit `SOCDOF - TS/` vergleichen (Rechnungen, Artikel, Kasse,
      Einkauf, Buchhaltung, Projekte, Flotte, Restaurant, Berichte, Benutzer, Textwerk, Editor …)

## Anzeige: Leinwand und Skalierung

- [x] Kein eingefrorenes, verzerrtes Bild mehr nach einer Größenänderung der Leinwand: die Leinwand ist
      eine CSS-Box von `100 % × 100 %`, die der Browser bei jeder Panel-, Split- oder Devtools-Änderung
      selbst neu setzt — ohne Fenster-`resize`, also ohne dass irgendwer einen Frame anforderte. Nun
      beobachtet ein `ResizeObserver` die Box (`crates/web/src/lib.rs`, `observe_canvas_size`) und stößt
      jeden Wechsel als Neuzeichnen an; `sync_canvas_size` meldet, ob der Backing-Store nachziehen musste,
      und der Host fordert dann sofort einen Frame an. Das alte Bild blieb sonst gestreckt stehen: Icons
      in einer einzigen Spalte, Taskbar unter dem sichtbaren Bereich
- [x] Messbar von innen statt über Bildpunkte: `window.socdofView` veröffentlicht pro geändertem Frame
      `screen`, `pixelsPerPoint`, `zoom`, `canvas`, `client` und `dpr` (Debug-Hook, kostet einen
      JSON-String pro Änderung). Damit ist belegbar, dass 1440 × 900 bei Geräteskalierung 2 als
      1440 × 900 Punkte mit Canvas 2880 × 1800 gemalt wird — der Screenshot des Vorschau-Panels skaliert
      dagegen auf die Panelgröße und taugt nicht als Maß
- [x] Live geprüft (Browser, `/rust/`, Konto yYuri): Desktop bei 1440 × 900 mit DPR 2 (Raster 2 Spalten ×
      6 Reihen, Taskbar vollständig am unteren Rand mit Suche, Web-Vorschau, DE, Ton, Nachtlicht,
      Vollbild, Uhr), bei 1280 × 800 mit DPR 2 und bei 720 × 520 — nichts abgeschnitten, nichts verschoben
      Bilder: `docs/artifacts/gui-parity/r90-{1440x900-dpr2,1280x800-dpr2,720x520-dpr2}-desktop.png`,
      Anmeldebilder `r90-1440x900-dpr2-login.png` und `r90-720x520-dpr2-login.png` (nur die Anzeige war
      für die Aufnahme auf 70 % bzw. 85 % verkleinert, die App rechnete weiter mit der echten Größe)
- [x] Anmeldung landet weiterhin im selben Bild auf dem Desktop (Tests aus Runde 89 unverändert grün)
- [x] Anmeldung im Browser selbst durchgeklickt (echte 1440 × 900, ohne CSS-Transformation): nach dem
      Ladebild ist der nächste gemalte Frame der Desktop, keine Karte dazwischen; `socdof_parity()` zeigt
      `signedIn: true` und 22 Regionen, `window.socdofView` `screen 1440 × 900`
      Beleg: `docs/artifacts/gui-parity/r90-1440x900-login-to-desktop.png` (Datei 2160 × 1350 Bildpunkte,
      also Verhältnis 1,5 — der Durchlauf lief im Vorschaufenster, dessen Skalierung der Monitor bestimmt)
- [x] Derselbe Übergang bei **erzwungener** Geräteskalierung 2: eigener Mess-Harness
      `scripts/gui-parity/login-transition-capture.mjs` startet Chromium über Playwright, setzt
      `Emulation.setDeviceMetricsOverride` (1440 × 900, `deviceScaleFactor: 2`), prüft
      `devicePixelRatio === 2` und klickt die Anmeldung mit echten Maus-/Tastatur-Events durch. Gemessen:
      `socdofView` `screen 1440 × 900` / `pixelsPerPoint 2` / `canvas 2880 × 1800`; Frame-Folge
      `auth-window` × 2 → `gate-empty` × 26 → `desktop`, danach kein Formular-Frame, Desktop einen Frame
      nach dem Ladebild, 8 Kacheln in zwei Spalten (x = 24/128), Taskbar-Unterkanten 891/895 ≤ 900
      Beleg: `docs/artifacts/gui-parity/r90-1440x900-dpr2-login-to-desktop.png`,
      Messwerte `target/login-transition-summary.json`

## Desktop: Rechtsklick und Taskleiste

- [x] Rechtsklick auf dem Desktop: das Menü öffnet sich und verdrängt Startmenü, Suche und
      Task-Ansicht, statt über ihnen stehen zu bleiben und ihre Klicks zu schlucken
- [x] Rechtsklick auf eine Kachel: dasselbe Fenstermenü wie in der Leiste (Öffnen, Wiederherstellen,
      Fokussieren, Minimieren, Schließen), Oberkante am Mauszeiger statt über der Leiste
- [x] Rechtsklick auf eine Kachel im Startmenü öffnet dasselbe Menü; das Startmenü bleibt dahinter
      offen und schließt beim Ausführen eines Eintrags
- [x] Vollbild unten rechts und im Wandpapier-Menü schaltet den Browser wirklich in den Vollbildmodus
      (Fullscreen-API; der Web-Runner ignoriert die Fenster-Anforderung)
      Belege: docs/artifacts/gui-parity/r97-tile-menu-light.png,
      r97-tile-menu-dark.png und r97-start-tile-menu-light.png
- [x] Sprachwahl unten rechts öffnet die Karte auch auf einem leeren Desktop (vorher wurde sie nur
      gemalt, solange ein Fenster offen war); Escape schließt sie
- [x] Lautsprecher unten rechts schaltet im Browser den Ton ein und aus und zeigt den Zustand;
      im Desktop-Fenster bleibt er ein Hinweis, weil dort noch keine Tonausgabe existiert
      Bilder: docs/artifacts/gui-parity/r91-desktop-menu-light.png,
      r91-desktop-menu-dark.png und r91-language-picker.png

## Anmeldung und Sperren

- [x] Anmelden und Entsperren landen im Desktop, statt auf der Konto-Karte „Angemeldet“:
      `auth()` nimmt die Ansicht des Bildes **vor** dem Abschluss der Anmeldung (`tick_sign_in`), damit das
      Anmeldebild nicht in die Karte umspringt; `gallery.rs` überspringt die Karte für ein angemeldetes
      Konto und fordert sofort ein Neuzeichnen an. Vorher blieb die Karte stehen, bis ein Tastendruck oder
      eine neue Fenstergröße einen Frame auslöste — im nativen Fenster bis zu 15 Sekunden lang
- [x] Web-Host zeichnet die Konto-Karte nicht mehr ohne Konto: ein wiederhergestellter oder abgelaufener
      Zustand fällt auf den Anmeldebildschirm zurück (`crates/web/src/lib.rs`)
      Bilder: `docs/artifacts/gui-parity/r89-{login-before-signin,before-fix-signin-card,after-signin-desktop}.png`
- [x] Tests `a_signed_in_session_paints_the_desktop_instead_of_the_account_card` und
      `a_sign_in_that_finishes_in_the_frame_does_not_paint_the_account_card`: ein angemeldetes Konto malt
      den Desktop (Icon-Texte vorhanden), und das Bild, in dem die Anmeldung fertig wird, malt die Karte nicht

## Einstellungen (rund um die einzelnen Bereiche)

- [x] Anzeige: Skalierung und Nachtlicht wendet der Browser beim Start und in jedem Frame an
      (`native_display_settings_v1` → `SettingsState::load_display_effects`, Overlay-Layer im Host)
- [x] Anzeige: die Leinwand bekommt ihre Gerätegröße aus `devicePixelRatio` statt aus dem Zoom;
      vorher malte die App bei 110–150 % nur die linke obere Ecke (Beleg `r87-settings-display-saved.png`)
- [x] Ton: echte Klangwiedergabe im Browser (`crates/web/src/audio.rs`), Klick beim Öffnen einer App,
      Probehören nur aktiv, wenn Ton an und Lautstärke über 0; nativ bleibt der Knopf mit Begründung aus
      und der irreführende Hinweis „kein Audio-Backend“ erscheint nur noch dort
- [x] Anzeige-Tab: toter Schalter „Seitenleiste eingeklappt“ entfernt (die Vorlage kennt ihn nicht),
      i18n-Schlüssel in de/en/fr/es gelöscht, Katalog 3.053 Keys
- [x] Konto-Vorlieben (Sprache, Akzent, Darstellung, Ton) gehen beim Speichern an den Host zurück und
      werden nach dem Neuladen erneut angewandt
- [x] Nachweis nach Neuladen: 125 % und Nachtlicht stehen schon am Anmeldebildschirm, im Desktop und in
      den Einstellungen; Lautstärke 80 % und „Aktiviert“ bleiben stehen; Probehören startet einen Ton
      (Zähler `__socdofSoundClicks`), Strg+K öffnet die Suche
      Bilder: `docs/artifacts/gui-parity/r87-{settings-after-reload-login,after-reload-desktop,settings-display-saved,settings-shortcuts,shortcut-ctrl-k,settings-audio-after-reload}.png`
- [x] Personalisierung wie `SettingsModule.tsx`: Hintergrundbild-Unschärfe 0–30 px (Presets 0/6/14/24),
      Startmenü-Unschärfe 0–20 px, Taskbar-Tönung Standard/Akzent/Glas/Dunkel, Schriftgröße 90–150 %,
      dieselben Beschriftungen und Defaults wie die Vorlage, `PersonalizationDraft::validate()` begrenzt
      die Werte; gespeichert in `native_personalization_settings_v1`, nach dem Neuladen wieder angewandt
- [x] Schriftgröße skaliert die Textstile (`theme::apply_text_scale`), nicht mehr den Zoom: ein Zoom
      verkleinert auch den Punktraum, im Browser rutschten Taskbar und Fenster aus dem Bild
- [x] Werksreset (`SettingsTab::Reset`) mit Rückfrage: Theme, Skalierung, Nachtlicht, Suche, Kürzel, Tray,
      Ton und Personalisierung zurück auf die TS-Defaults, Portable-Ordner und `location.json` bleiben
- [x] Gedimmte Attrappen entfernt: „Verbindungen“ und „Kalender“ gibt es nicht mehr als Navigationszeile
      (`NavEntry::Unavailable`/`unavailable_row` gelöscht), die Einstellungen haben jetzt 16 Sektionen
- [x] Theme-Wechsel Hell/Dunkel mit Neuladen belegt (`r88-theme-*-after-reload.png`)
- [ ] Monitor-Layout schreiben, Briefkopf in allen Renderern
- [ ] Google-/iCal-Verbindungen und die Windows-App bleiben zu bauen (keine Zeile mehr dafür in der App)
- [ ] Bei 150 % Schriftgröße schneidet der „Speichern“-Knopf am Fensterrand an (Sektion scrollt, Knopf liegt knapp darunter)

## Suche im Desktop (Spotlight)

- [x] Karte auf den Aufbau der Vorlage umgebaut: 672 Punkte breit, 80 Punkte unter dem Rand,
      Kopfzeile nur mit Lupensymbol, rahmenlosem Suchfeld und Strg-K-Chip
- [x] Zeilen mit farbiger Kachel, Titel, Beschreibung, Status-Chip; genau eine Akzentauswahl
- [x] Module aus der App-Leiste mit `app_store_desc_<slug>`, Befehle mit Kategorie, Neu-Aktionen
- [x] Fußzeile „↑↓ Navigieren · Enter Auswählen · Esc Schließen“ mit „SOCDOF Spotlight“,
      Leerzustand mit Suchbegriff, Datensätze ab zwei Zeichen (max. fünf je Art)
- [x] Elf neue Texte plus vier App-Beschreibungen in de/en/fr/es, Katalog 3.035 Keys
      Bilder: `docs/artifacts/gui-parity/r85-spotlight-{light,dark,search}.png`
- [ ] Gruppenüberschriften „Apps“, „Aktionen“, „Daten“ über den Blöcken
- [ ] Hervorhebung des Treffers im Titel wie in der Vorlage

## Datenverwaltung und Portable-Version

- [x] Portable-Modus: Datenordner auswählen (Ordner-Dialog im Desktop, Ordnerauswahl im Browser)
      oder eintippen; der aktive Ordner steht mit „Portable“/„Standard“ über dem Feld
- [x] Portable-Modus: „Daten dorthin verschieben“ kopiert Datenbank und Sicherungen, vergleicht die
      Größen und setzt erst danach den Zeiger (`location.json` nativ, IndexedDB-Pfad im Browser);
      bei Fehlern wird die Kopie zurückgenommen und der alte Ordner bleibt aktiv
- [x] Portable-Modus: beim Start den Datenordner aus den Einstellungen verwenden (`DataPaths.portable`,
      `crates/core/src/data_paths.rs`; Web-Speicher liest den Ordner-Schlüssel vor dem alten `sqlite`-Schlüssel)
- [x] Fehlerfälle mit klarer Meldung: relativer Pfad, gleicher Ordner, nicht beschreibbarer Ordner,
      fehlender Speicher (`settings_folder_error_*` in de/en/fr/es)
      Bilder: `docs/artifacts/gui-parity/r86-portable-{active,error,moved}.png`

## Rechnungsformular und Einkauf

- [x] Formular als Seite wie `InvoicesModule.tsx`: Datumszeile `TT.MM.JJJJ`, Betreff, Rabattspalte,
      SdI-Karte, Summen rechtsbündig; unter 640 Punkten gestapelte Köpfe
- [x] Einkauf wie `PurchasesModule.tsx`: Icon + Titel ohne Karte, gestapelte Aktionen, KPI 18/34,
      Journal-Köpfe in de/en/fr/es
      Bilder: `docs/artifacts/gui-parity/r82-purchases-{896,432}-{light,dark}.png`,
      `r82-invoice-form-{896,432}-{light,dark}.png`
- [ ] Dritter Fußknopf „Rechnung freigeben & Buchen (Post)“ (braucht Buchungsschritt im Core)
- [x] Datumswähler statt Textfeld (`controls::date_field` in Rechnungsformular und
      benutzerdefiniertem Zeitraum), Stammdaten-Hinweisband unter der Bedingung der Vorlage
- [x] Dashboard wie `Dashboard.tsx`: fünf KPIs inkl. Kassenumsatz, sechs Zeiträume mit Datumsfeldern,
      Warn-Center, Schnell-Startcenter mit Lagerbuchung
      Bilder: `docs/artifacts/gui-parity/r83-dashboard-{896,432}-{light,dark}.png`
- [x] Kontakte wie `ContactsModule.tsx`: Kopfkarte, Filter-Pillen mit Zählern, Suche, Karten-Grid
      Bilder: `docs/artifacts/gui-parity/r83-contacts-{896,432}-{light,dark}.png`
- [ ] Dashboard: Spalte „Letzte Lagerbuchungen“ (braucht Lagerbewegungen in `DashboardData`)
- [ ] Dashboard: kleine Status-Icons in den KPI-Fußzeilen (Pfeil ist vorhanden)

## Belegte Abläufe (frischer Vorschau-Build)

- [x] Anmelden mit Ladebildschirm, Übergang und Desktop
      Bilder: `target/auth-final/02-loading.png`, `03-transition.png`, `04-desktop.png`
- [x] Schutz-Hinweis am X, danach echtes Beenden mit Endbildschirm
      Bilder: `target/auth-final/07-cooldown.png`, `08-shutdown.png`, `09-restarted.png`
- [x] Sperrbildschirm mit X oben rechts, Rückfrage und Beenden
      Bilder: `target/auth-final/12-lock.png`, `13-lock-quit.png`, `14-after-confirm.png`

## Dabei geänderte Dateien

- [x] `crates/web/src/lib.rs` — Endbildschirm mit „Neu starten“ und Beenden über das X
- [x] `crates/ui/src/desktop.rs` — Desktop-X schließt direkt, Schutz nur in der Schutzzeit
- [x] `crates/ui/src/auth.rs` — Schutz-Abfrage und ausblendender Übergang
- [x] `crates/ui/src/auth_screens.rs` — Beenden-Flag und Prüfregion am Sperrbildschirm-X
- [x] `crates/ui/src/auth_kit.rs` — Prüfregion für die Bestätigungsknöpfe
- [x] `crates/ui/src/shell.rs` — Prüfregionen für Energie-Menü und Startleiste
- [x] `crates/ui/src/i18n.rs` + 4 Sprachdateien + Katalog — Texte für den Endbildschirm

## Erhalten

- [x] Einstellungen-App mit eigenem Gesicht (`target/auth-final/05-settings.png`)
- [x] „…“-Kürzung langer App-Namen (`target/auth-final/10-start.png`, Desktop)
- [x] Blauer Fokusrahmen direkt am Feld (`target/auth-final/06-settings-focus.png`)

## Prüfungen

- [x] Formatierung, Stilprüfung, `--lib settings` 44, `settings_parity` 9, `phone` 17
- [x] Knopf-Runde (45/45, 0 Konsolenfehler) nach dem Umbau
- [x] Visuelle Golden-Suite (2/2, keine Golden-Datei geändert)
- [x] `trunk build --release` grün, Vorschau kopiert

## Abgleich mit der Vorlage

- [x] Werkzeugleiste so kompakt wie die Vorlage (`05-settings.png`, `15-settings-home.png`)
- [x] Eigene violette App-Kachel statt dunklem Streifen
- [x] Startseite mit Hero „Übersicht & Schnelleinstieg“ und Karte „Zuletzt gesucht & Schnelleinstieg“
- [x] Text und Knopf überlappen nicht mehr (`Profil anpassen` bleibt rechts)
- [x] Geändert: `crates/ui/src/settings.rs`, vier Sprachdateien, Katalog, `crates/ui/src/i18n.rs`

## Danach

- [ ] Rechnungen wie die Vorlage
- [ ] Übrige Apps wie die Vorlage

## Rechnungen (2026-12-03)

- [x] Liste ohne Modul-Hero, gemeinsame kompakte Werkzeugleiste
- [x] Statusfilter mit Zählern, Suche, Vorlagen, Neue Rechnung mit Icons
- [x] Journal mit sieben Spalten, Statusbadge, Fälligkeit, Öffnen, leerer Zustand
- [x] Status „Offen“ wie die Vorlage
- [x] Belege `20-invoices.png`, `21-invoices-list.png`, `22-invoice-detail.png`, `24-invoices-side-by-side.png`
- [ ] XML-/FatturaPA-Import (kein Parser in Rust)
- [ ] Hinweisband bei unvollständigen Stammdaten
- [ ] Formularzeile bei 896 Punkten (Einzelpreis wird rechts abgeschnitten)

## Einkauf-Liste (2026-12-04)

- [x] Hero mit Kachel, Titel, Untertitel, „Nachbestellen (Amazon)“ und „+ Neue Bestellung anlegen“
- [x] 2×2-KPI-Karten mit Icon-Kacheln und farbigen Werten
- [x] Suche und Status-Chips mit Zählern in einer Werkzeugleiste
- [x] Journal mit sieben Spalten, Zeilenaktionen und Warenkorb-Leerzustand
- [x] Belege: `target/auth-final/30-purchases.png`, `31-purchases-filter-empty.png`,
      `32-purchases-side-by-side.png`
- [x] Prüfungen: `fmt`, Clippy `-D warnings`, `--lib purchases` 17, `--lib invoices` 14, `--lib i18n` 12,
      `--test phone` 17, `--test settings_parity` 9, `--test forms` 8, `trunk build --release`
- [ ] Offen: Amazon-Kanal, Lieferantenfilter der Vorlage, Formularfelder Datum/Betreff/Rabatt/SdI

## Runde 83 — Anmeldung, Desktop, Leinwand

- [x] Zweiter Anmelde-Bildschirm entfernt: 260 ms Überblenden (`auth::desktop_fade`) in `gallery.rs` und
      im Web-Host; Vorschau-Szene `AuthTransition`, `transition_preview`, i18n-Key und zwei Goldens entfallen
- [x] Browser-Leinwand bleibt auf dem Panel (`sync_canvas_size` setzt die CSS-Box auf `100%`, Backing über
      `ctx.pixels_per_point()`); Zoom nur noch bei Abweichung
- [x] Einrichtungs-Assistent speichert Sprache/Darstellung/Akzent als Konto-Vorlieben
  (`AuthState::create_account`)
- [x] Live im Browser: Assistent, Konto, Anmeldung, Desktop, Startmenü, Suche, Kontakte-App
      Belege: `docs/artifacts/gui-parity/r84-{desktop3,startmenu3,search2,contacts}.png`
- [x] Gates: `cargo fmt`, clippy ui+web `-D warnings`, `--lib` 486, `--test desktop_chrome` 7,
      `trunk build --release`
- [ ] „Abmelden“ im Energie-Menü live prüfen: Klick im Vorschaufenster ohne Wirkung, Hover kam an
- [ ] Einstellungen Abschnitt für Abschnitt durchklicken (Anzeige-Skalierung setzen, Speichern, Neustart)
- [ ] Vorlieben-Korrektur neu bauen und im Browser mit einem frischen Konto gegenprüfen

## Runde 88 — Rechtsklick-Menüs (2026-12-06)

- [x] Taskleiste: Rechtsklick auf einen angehefteten/laufenden Knopf öffnet ein Fenstermenü
      (`taskbar_app_menu`, `taskbar_menu_entries`, `TaskbarMenuAction`): Wiederherstellen/Fokussieren,
      Minimieren, Schließen; nicht laufende App nur „App öffnen“
- [x] Menü über der Leiste verankert, damit es keinen Taskleisten-Knopf verdeckt; Leiste löscht es nur
      noch bei einem Klick auf der Leiste selbst
- [x] Alle Overlays von `Order::Tooltip` auf `Order::Foreground`: Tooltip-Flächen sind nicht
      trefferfähig, deshalb taten Wandpapier-, Ordner- und Task-Ansicht-Menü nichts
- [x] Menüzeilen melden ihr Rechteck an den Parity-Hook (`menu-entry`), Tests klicken sie über die
      Beschriftung
- [x] Neuer Test `crates/ui/tests/taskbar_menu.rs` (4): jede Aktion einmal am Fensterzustand geprüft,
      dazu Escape, Wandpapier-Klick, Startmenü und der Fall „kein toter Eintrag“
- [x] Live im Browser geprüft (Playwright, echte Maus): Pin-Menü, Escape, Startmenü verdrängt es,
      Wandpapier-Menü mit zehn Einträgen, „Widgets“ öffnet die App
      Belege: `docs/artifacts/gui-parity/r95-taskbar-menu-{light,dark}.png`,
      `r95-desktop-menu-{light,dark}.png`, `r95-desktop-menu-entry.png`
- [x] Gates: `cargo fmt`, Clippy ui+web `-D warnings`, `--lib` 497, `--test desktop_chrome` 9,
      `--test visual` 2, `--test settings_parity`, `trunk build --release`
- [x] Laufendes Fenster im Browser beobachtbar: `crates/web` zeichnet über `desktop_with_content` echte
      Fenster mit den `*_window`-Renderern, behält den `WindowManager` über die Frames und meldet
      `windows: [{app, title, minimized, active}]` im Parity-Hook
- [x] Sichtbares Fenster bietet im Taskleisten-Menü jetzt Fokussieren, Minimieren, Schließen
      (`TaskbarMenuAction::Focus` → `WindowManager::focus`), minimiert Wiederherstellen und Schließen
- [x] Erstes Bild eines öffnenden Menüs sitzt richtig: Höhe vorab aus fester Zeilenhöhe, Fläche an der
      Oberkante gesetzt statt `pivot(LEFT_BOTTOM)`; `taskbar-menu-card` im Parity-Hook, Test vergleicht
      ersten sichtbaren Frame mit der Endlage
- [x] Escape verbraucht der Frame, solange das Menü offen ist — vorher schloss dieselbe Taste zusätzlich
      das Modulfenster (dessen Escape bedeutet „zurück“)
- [x] `--test taskbar_menu` 6 Tests (neu: Fokussieren eines zweiten Fensters, erste Menülage, Escape
      verlässt den Desktop nicht und lässt das Fenster stehen)
- [x] Live im Release-Build (Playwright, echte Maus, 1440 × 900, DPR 2, hell und dunkel): Fenster über
      die Leiste gestartet, Rechtsklick auf den laufenden Knopf, Fokussieren/Minimieren/Wiederherstellen/
      Schließen je einmal am Fensterzustand abgelesen, dazu Escape, Klick daneben, Startmenü, Task-Ansicht
      und „zweiter Knopf ersetzt das Menü“
      Belege: `docs/artifacts/gui-parity/r96-taskbar-window-{light,dark}.png`,
      `r96-taskbar-running-menu-{light,dark}.png`, `r96-taskbar-minimized-{light,dark}.png`
- [ ] Offen: dieselbe Kette im nativen Fenster von Hand prüfen
- [x] Pin-Liste aus `PINNED_TASKBAR` lösen: `ShellState.taskbar_pins`, Leiste zeichnet daraus, Anheften/Ablösen im App-Menü (Leiste, Desktop-Kachel, Startmenü-Kachel) mit Trennlinie
- [x] „Vom Desktop entfernen“ blendet die Kachel über `IconGrid::hide` aus; das Startmenü-Menü bietet „Zum Desktop hinzufügen“
- [x] `DesktopLayout.taskbar_pins` (`Option<Vec<String>>`) und `hidden_icons`; Web-Host lädt sie nach dem Modulraster und speichert sie über `DesktopOutcome::taskbar_pins_changed`/`hidden_icons_changed`; das native Fenster speichert und lädt dieselben Felder
- [x] Wandpapier-Upload im Browser: `crates/web/src/upload.rs` (verstecktes `<input type=file>`, `image/*`, `array_buffer()`,) dekodiert mit `decode_image_rgba` und speichert über `save_wallpaper`; Abbruch ändert nichts, ein noch nicht gemeldeter Dialog blockiert den nächsten Klick nicht
- [x] Web-Host startet die Sitzung beim Anmeldeübergang (`begin_session`): vorher wurde `apply_user_session` bei einer normalen Anmeldung nie erreicht, Vorlieben/Hintergrund/Layout kamen nicht an
- [x] Tests: `--test taskbar_menu` 11 (neu: Anheften/Ablösen am Leistenknopf mit Zustand und Flag, Entfernen/Wiederherstellen über Startmenü mit Flag), `--test desktop_chrome` 9 (Menüzeilen je Zustand, Kachel-Zeilen)
- [x] Live im Release-Build (Playwright, echte Maus, Reload-Runden): Anheften → Knopf → Reload bleibt; Ablösen → weg → Reload bleibt weg; Entfernen → Kachel weg → Reload bleibt weg → Startmenü holt sie zurück; Upload → blaues Bild → Reload bleibt; Abbruch unverändert; alle Taskleisten-Knöpfe, Sprachchip und alle neun Wandpapier-Einträge ändern etwas
      Belege: `docs/artifacts/gui-parity/r98-tile-menu-{light,dark}.png`
- [ ] Offen: `+ Neuer Ordner` nur für die Sitzung, Icon-Positionen/Fenstergeometrie im Web-Host ungespeichert, natives Fenster von Hand prüfen
- [x] Ordner reload-fest: Web-Host lädt/speichert `DesktopLayout.folders` (Dateien über `folder_id`), `folders_changed` schreibt die Liste, `+ Neuer Ordner` überlebt die erneute Anmeldung
- [x] Ordnermenü „Vom Desktop entfernen“ + `DesktopLayout.hidden_folders`; die Desktop-Schleife überspringt verborgene Kacheln, das Wandpapier-Menü bietet „Verborgene Ordner einblenden“ nur bei Bedarf
- [x] `icon_positions` im Web-Host gespeichert (Ziehen/Anordnen), nach dem Reload wiederhergestellt; native Shell lädt/speichert dieselben Ordner- und Versteck-Felder
- [x] Parity-Ziele für die Sonden: `folder`, `folder-tab`, `asset`, `modal-button`
- [x] Tests: `--test taskbar_menu` 12 (neu: Ordner anlegen, Ordner verstecken, Wandpapier holt ihn zurück), `--test desktop_chrome` 9, `--test visual` 2
- [x] Live (Playwright, echte Maus, Reload-Runden): Ordner anlegen → Reload → da; Datei in den Ordner → Reload → im selben Ordner; Ordner verstecken → Reload → weg → wieder eingeblendet; gezogene Kachel → Reload → gleiche Zelle; r98-Sonde (Anheften/Ablösen, Entfernen, Upload, Taskleisten-Knöpfe) weiter grün
      Belege: `docs/artifacts/gui-parity/r99-folder-{created,file,file-reloaded}.png`
- [ ] Offen: natives Fenster von Hand prüfen; Fenstergeometrie im Browser bleibt absichtlich Sitzungssache
- [x] Reiner Browser-Reload ohne Passwort: Sitzungs-Token in `sessionStorage`, `AuthState::resume` + `Store::find_user`; Sperren/Abmelden löscht das Token; Beleg in `probe-r99` (kein Login nach dem Reload)
- [x] Leerer Ordnerbestand bleibt leer: nach „Ordner auflösen“ aller Ordner zeigt der Reload keinen Ordner, keinen Startzustand und keinen Default-Ordner; das Wandpapier-Menü bietet dann keinen Ordner-Eintrag an
- [x] Desktop-Steuerleiste durchgeklickt: Minimieren, Vollbild, X → Shutdown-Screen; Reload startet die App in derselben Sitzung neu
- [x] Fenstergröße/-position bleiben Sitzungssache — kein sichtbarer Eintrag verspricht ihre Fortdauer
- [ ] Offen: natives Fenster von Hand prüfen; Fenstergeometrie im Browser absichtlich nicht persistiert
- [x] Kalender öffnet beim Start den heutigen Monat: `AppointmentsState::default` liest `now_millis()` statt `SAMPLE_NOW_MS`; `seeded()` (Tests) und `capture_calendar` (Goldens) setzen den Beispielmonat ausdrücklich
- [x] Widget-Karte „Tageskalender & Agenda“ übersetzt: `WidgetLabels` trägt lange Wochentage und kurze Monatsnamen in de/en/fr/es, Test `the_calendar_card_names_the_day_in_the_ui_language`
- [x] Die 88 Goldens vollständig neu erzeugt und geprüft (`--test visual` 2, Update- und Prüflauf) — der in Runde 101 abgebrochene Lauf ist damit abgeschlossen
- [ ] Offen: die übrigen Apps einzeln durchgehen (Rechnungen, Artikel, Kasse, Einkauf, Buchhaltung, Projekte, Berichte …)

## Runde 103 — die neun Einzel-Apps (2026-12-07)

- [x] Jede App der Mission nativ gerendert (`socdof-ui-preview.exe <szene>`) und mit ihrem TS-Modul
      verglichen: Rechnungen, Artikel, Kasse, Einkauf, Buchhaltung, Projekte, Berichte, App Store,
      Einstellungen
- [x] Artikel: Liste über die volle Fensterbreite mit acht Spalten (Name, Artikelnummer, Kategorie,
      Einkaufspreis, Verkaufspreis, Marge, Bestand, Status) über `table_columns`/`table_cell` statt
      `egui::Grid`, Beträge rechtsbündig wie `text-right` in `ProductsModule.tsx`, Währung aus
      `ProductsState.currency_symbol` (Firmenprofil) statt festem `€`; drei neue Keys in de/en/fr/es,
      Katalog 3.122; Test prüft die vier neuen Spaltenköpfe und den Marge-Betrag
- [x] Buchhaltung: Journal als sechsspaltige Tabelle über die volle Breite
- [x] Berichte: `format_hours` folgt der Sprache (`0,00 h` / `0.00 h`); Rechnungstabelle in voller
      Breite mit rechtsbündigem Brutto
- [x] Berichte zeigten trotz drei Rechnungen Nullwerte: das Modul lädt mit der Frame-Uhr neu, der
      Demo-Seed fällt aus dem 30-Tage-Fenster — `ReportsState.pinned_now` pinnt die Uhr für Vorschau
      und Goldens, die Vorschau-Szene legt die Beispielrechnungen an (410,25 € Brutto, 1,50 h)
- [x] Projekte, Flotte und Restaurant: Beträge über `Money::format_localized`, Stunden in der
      Sprache der Oberfläche (`5,4 h` / `5.4 h`), Test
      `formats_budget_and_hours_in_the_interface_language`
- [x] Neue Vorschau-Szene `projects`, damit auch die Projektverwaltung ein natives Rendering hat
- [x] Gates: `cargo fmt --all -- --check`, Clippy `-p socdof-ui --all-targets -D warnings`,
      `--lib` 501, `--test visual` 2 (Update- und Prüflauf)
- [x] Goldens bewusst neu: `light|dark-{de,en,fr,es}-reports.txt`
- [x] Belege `docs/artifacts/gui-parity/r103-{invoices,products,pos,purchases,accounting,reports,app-store,settings-general,projects}-{light,dark}.png`
- [ ] App Store: Farbverlaufs-Hero mit den drei Kennzahlen (Apps/Aktiv/Pakete) und der Umschalter
      `Alle Apps`/`App-Pakete` samt Paket-Katalog wie `AppStoreModule.tsx`
- [ ] Artikel: Bild, Spalte „An Kunden vergeben“ und die Aktionsknöpfe der Vorlage
- [ ] Browser-Bundle bleibt auf Runde 101 (kein wasm-C-Compiler für `sqlite-wasm-rs`)

## Runde 104 — App Store und Artikel auf Referenzniveau (2026-12-07)

- [x] App Store: Farbverlaufs-Kopffeld (Mesh aus slate-950/indigo-950/slate-900) mit Titel,
      Beschreibung und drei Kennzahlen aus echtem Zustand (`Apps` = geladener Katalog, `Aktiv` =
      aktive Module, `Pakete` = Paketkatalog)
- [x] App Store: Umschalter `Alle Apps (20)` / `App-Pakete (4)` im Modulzustand (`AppStoreTab`),
      Suche filtert beide Listen, eigener Leerzustand je Liste
- [x] App Store: vier Pakete im Core (`app_store::BUNDLES` — Schule, Handel/ERP, Gastronomie, Office)
      mit übersetzten Texten, Akzent, Modulliste; `bundle_active_count` und `install_bundle` lesen den
      Aktivierungszustand und schalten inaktive, lizenzierte Module über `set_active` ein
- [x] App Store: Paketkarte zeigt Modulzustände (`Kalender · Aktiv`), Fortschritt `3 / 5` und
      `Alle Apps aktiv` statt des Knopfs, sobald alles installiert ist
- [x] 28 neue Keys in de/en/fr/es (Hero, Tabs, Kennzahlen, vier Pakete, Leerzustände), Katalog 3.154
- [x] Neue Vorschau-Szene `app-store-bundles`
- [x] Artikel: zehn Spalten wie `ProductsModule.tsx` — Bild (Emoji-Kachel), Name, Artikelnummer,
      Kategorie, EK, VK, Marge, Bestand (Menge + Einheit in der Pille), `An Kunden vergeben`, Aktionen
- [x] Artikel: `An Kunden vergeben` aus den echten Kassiervorgängen (`ProductsState.sold`, neu
      berechnet sobald die Zahl der Kassenbons steigt), Beträge rechtsbündig und deutsch
- [x] Artikel: Aktionsknöpfe Bearbeiten, Bestand buchen, Duplizieren, Löschen (Icons mit Tooltip,
      nach der Zeilenschleife angewendet)
- [x] Tests: `bundles_cover_catalogue_modules_and_install_through_the_store`,
      `filters_the_bundles_by_their_translated_text`,
      `counts_the_units_handed_to_customers_from_the_counter_sales`; App-Store-Check der visuellen
      Suite auf den neuen Tab `Alle Apps (20)` umgestellt
- [x] Gates: `cargo fmt --all -- --check`, Clippy `-p socdof-ui --all-targets -D warnings`,
      `--lib` 504, `--test visual` 2 (Update- und Prüflauf)
- [x] Belege `docs/artifacts/gui-parity/r104-{products,app-store,app-store-bundles}-{light,dark}.png`
- [ ] App Store: Kartenaktionen je Modul (Öffnen, An Desktop/Taskleiste anheften) und
      „Ordner aus Paket anlegen“
- [ ] Artikel: echtes Produktbild statt Emoji; `An Kunden vergeben` aus Rechnungspositionen, sobald
      die Rust-Rechnungsposition einen Produktbezug hat
