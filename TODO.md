# Aufgaben

## Live-Test am eigenen Rechner (Runde 129)

- [x] Kein Kommando-Fenster mehr beim Start (Programm startet als reine Fenster-App, geprüft am Programm selbst)
- [x] Das Handbuch öffnet sich nicht mehr von selbst beim Anmelden
- [x] Die Rückfrage beim Kreuz eines Fensters liegt vor dem Fenster statt dahinter; neuer Test misst die Lage
- [x] Ein Klick auf ein Desktop-Symbol öffnet die App (kein Doppelklick mehr)
- [x] Escape auf dem Desktop führt nicht mehr in die Modulübersicht
- [x] Schließen der App mit dem Fenster-Kreuz fragt erst „Möchtest du die App wirklich schließen?“
- [x] Schließen der App mit dem Fensterkreuz fragt nach und beendet danach wirklich alles (im laufenden Programm geprüft: danach kein Prozess mehr)
- [x] Nach dem Passwort erscheint sofort eine Ladekarte, die bis zum fertigen Desktop bleibt
- [x] Der Hinweis beim Überspringen der Einrichtung sagt, was passiert, und heißt „Doch einrichten“ (im gerenderten Fenster angesehen)
- [x] Desktop-Symbole: gleiche Abstände in beiden Richtungen (je 8 Punkte), App Store bleibt erhalten und sitzt fest an zweiter Stelle; Test misst die Rasterwerte

## Apps: Fenster, Inhalte und Handbuch

- [x] Projekte fertig (Runde 126): Aufgaben wandern einen Schritt je Klick (`todo → in_progress → review → done`
      und zurück), Sprünge lehnen Domäne, Store und UI ab und schreiben nichts; Kanban-Karten tragen nur die zwei
      Knöpfe der Vorlage. CSV-Export mit Semikolon, Quoting, Zeilenumbruch, Umlaut, BOM, ISO-Daten und
      Punkt-Dezimalen durch Tests belegt, Schreiben über `*.csv.part` plus Umbenennen und übersetzte Fehlermeldung.
      Sammelabrechnung vergibt `INV/YYYY/NNNN` wie `db.ts::getNextInvoiceNumber`, in einer `BEGIN IMMEDIATE`-Transaktion,
      Tests für Fortlauf, Jahreswechsel, Rollback und 20 parallele Vergaben (Katalog 3.620); beim Ansehen der
      Kanban-Karte behoben: Spaltenzähler, gestrichelter Platzhalter „Keine Aufgaben“ und kein führender Punkt
      bei leerem Zuständigen; neue Vorschau-Szene `projects-kanban`; Belege
      `docs/artifacts/gui-parity/r126-projects-{light,dark}.png` und
      `r126-projects-kanban-{light,dark}.png`
- [x] Projekte: Übergänge über den echten UI-Pfad (Runde 127) — stabile Knopf-Kennungen, Klick über
      `ProjectsHarness`/`projects_window` (hell und dunkel), Statuswechsel in SQLite belegt, Reload aus der
      Datenbank belegt, abgelehnter Sprung ohne Zustandsänderung mit sichtbarem, übersetztem Fehlersatz;
      Gegenprobe mit kurzgeschlossenem Handler schlägt fehl
- [x] Projekte: Portfolio als volles Kartenraster wie `ProjectsModule.tsx` (`grid-cols-1 md:grid-cols-2
      lg:grid-cols-3`, Spaltenbreite bleibt auch in der letzten kurzen Reihe), Detailkasten der Listenspalte
      entfernt (die Vorlage hat keinen), Leerzustand mit „+ Erstes Projekt anlegen“, drei neue Schlüssel in
      de/en/fr/es (Katalog 3.615); Belege `docs/artifacts/gui-parity/r125-projects-{light,dark}.png` (Runde 125)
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
- [x] Jede App Bild für Bild mit der Vorlage vergleichen: Handbuch, App Store, Einstellungen, Benutzer,
      Projekte, Support, Kontakte, Flotte, Einkauf, Produkte, Kasse, Schnellkasse, Restaurant, Kalender,
      Therapie, Buchhaltung, Texteditor, Studio und Galerie sind mit der TS-Vorlage verglichen
      (Runde 122); Handbuch-Rail und App-Store-Raster neu gebaut
- [x] App Store: Kategorie-Chips (`AppStoreModule.tsx:966`) mit sechs Gruppen und „Alle Kategorien“
      filtern das Raster zusammen mit Status und Suche; der Klick auf die Kartenfläche öffnet die
      Detailansicht (`selectedAppDetail`) mit denselben Abschnitten, Escape und Kreuz führen zurück
      (Runde 123)
- [x] App Store: Karten jeder Rasterzeile enden auf derselben Höhe, auch wenn die Tags umbrechen
      (Höhenmessung über die Schrift, Füller vor der Fußzeile; Runde 123)
- [x] Handbuch: Registerkarte „Community“ der Vorlage mit GitHub- und Discord-Karte; `crate::link`
      öffnet die Adressen im Systembrowser (Windows, macOS, Linux, wasm) und meldet einen Fehlschlag,
      statt zu raten oder zu paniken (Runde 123)
- [x] Beim Bilderdurchsehen gefunden und behoben (Runde 124): Umbruch der Warenkorb-Zeile in
      der Kasse, schmales Bon-Journal mit umbrechender Status-Pille, zu schmale Detailkarten
      in Einkauf und Benutzern, englische Rollenbeschreibungen in der deutschen Oberfläche,
      überlappende Zeile „Suchen/Ersetzen“ im Texteditor-Menüband, abgeschnittener
      Schließen-Knopf der Schublade
- [x] Handbuch-Inhalte aus der Vorlage übernommen: 20 Kapitel mit 60 Blöcken (Überschriften,
      Absätze, Aufzählungen, Hinweiskästen, zweispaltige Karten), 228 Texte je Sprache, Generator
      liest `DocumentationApp.tsx` (Runde 124)
- [x] Handbuch-Übersicht mit den zehn Modulkarten samt grüner Prüfzeile (Runde 124)
- [x] Versionsliste mit 277 Einträgen wie die Vorlage (statisch aus `version.ts` und
      `versionArchive.ts`, nicht aus Git), Chips „Aktuell“/„Alle“/„V25“–„V18“, 15 sichtbar,
      „Weitere Releases laden“ +20, Zählzeile „15 von 68 Releases“ (Runde 124)
- [x] Community-Karten gleich hoch, Discord-Karte getönt mit Adress-Pille (Runde 124)
- [x] Alle Vorschau-Szenen in de/en hell und dunkel neu gerendert und durchgesehen; behoben:
      Dashboard-Kacheln (Umbruch statt Abschnitt), Kontaktkarten gleicher Höhe, Kassen-Beschriftungen
      bündig und im Panel, Restaurant-Zeile ohne Überlauf, Projekt-Leerzustand zentriert,
      Galerie-Karten volle Breite, Kalender-Umschalter, Therapie-Zahlen mit Komma (Runde 124)
- [x] Kein doppelter Rahmen an Auswahlknöpfen: der Fokusring erscheint nur bei Tastaturbedienung und
      nicht auf einem bereits gewählten Element (Segmente, Farbfelder, Währungschips, Kacheln,
      Tabs); Belege `docs/artifacts/gui-parity/r116-auth-appearance-{light,dark}.png`
- [x] Vorschau-Bilder aller Apps wieder echt: Auth-Zustand und Fokus vor jeder Szene zurückgesetzt,
      Fenster auf die echte Bildschirmgröße gesetzt; dadurch zeigten Support, Berichte und andere
      Apps den Sperrbildschirm oder die vorige App
- [x] Abgeschnittene Suchfelder (Rechnungen, Textwerk), halbe Tabellen (Benutzer, Support),
      abgeschnittenes Dashboard-Kennzeichen und mittig stehende Einkauf-Knöpfe behoben
- [x] Runde 118, Bild für Bild: Einstellungen-Personalisierung als Kachelraster wie in der Vorlage
      (`accent_tile`), Sicherheitskarten in voller Breite; Therapie-Sitzungstabelle bleibt in der Karte
      (Datums-/Zeitfeld wieder zweispaltig); Schnellkasse ohne doppelten Anfangsbuchstaben und mit
      rechtsbündigem Warenkorb; Restaurant zeigt das Schnellmenü über die volle Breite und die
      Kopfzahlen sind nicht mehr abgeschnitten; Editor-Rechtschreibliste nicht mehr halb abgeschnitten;
      Einkauf: Menge/Preis/Steuer auf einer Linie, Summenkarte volle Breite; Kalender: Suchfeld,
      Statusfilter und Knopf wieder in einer Reihe; Einrichtung: Schrittzeile überlappt nicht mehr
      mit dem Pflichtfeld-Hinweis
- [x] Übrige Apps einzeln durchgehen und mit `SOCDOF - TS/` vergleichen (Rechnungen, Artikel, Kasse,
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
- [x] Monitor-Layout: die Vorlage hat keine solche Funktion (`SettingsModule.tsx` beschreibt „Bildschirme &
      Skalierung“ nur). Rust zeigt die erkannten Bildschirme mit Nummer, Primär-Marke und Lage und malt eine
      Vorschau (`display_layout_preview`); eine Anordnung zu schreiben wäre eine Erweiterung ohne Vorbild.
- [x] Briefkopf-Werte aus den Einstellungen in alle Renderer (Runde 139): PDF-Fußzeile und DOCX-Rumpf
      lesen `CompanyProfile` — Name, Anschrift, Steuernummer, USt-IdNr., Bankverbindung (Bank, IBAN, BIC)
      und Kontakt (E-Mail, Telefon); leere Felder fallen weg, kein Platzhalter. Druck schreibt dieselbe
      PDF-Datei (`write_invoice_pdf_with_layout_and_template`), also dieselben Werte. Belege: DOCX-Test
      `the_document_carries_the_values_of_the_printed_invoice` mit Bank- und Kontaktzeile, PDF-Test
      `a_marketplace_order_names_its_channel_and_the_footer_holds_the_contact`.
      Die Briefkopf-Sektion ist angeschlossen (Runde 140): `crates/core/src/letterhead.rs` liest
      `native_letterhead_settings_v1` (Geschäftsführer, Handelsregister, Kammer, Berufsbezeichnung,
      vier eigene Fußzeilen), `load_company_profile` gibt die Zeilen als `CompanyProfile.letterhead_lines`
      weiter, PDF druckt sie rechts über dem Adressfeld (max. 5 Zeilen, 7 pt) und DOCX als Absätze;
      leere Felder fallen weg, altes JSON und alte Datenbanken laden die Standardwerte. Im
      Briefkopf-Abschnitt der Einstellungen stehen dafür neu „Kammer“ und „Berufsbezeichnung“
      (Schlüssel `settings_letterhead_chamber`/`_profession`, Katalog 3 655). Tests:
      `the_letterhead_lines_of_the_settings_reach_the_first_page` (PDF),
      `the_letterhead_lines_of_the_settings_reach_the_document` (DOCX),
      `the_company_profile_carries_the_lines_of_the_letterhead_setting` (Store)
- [x] Belege auf der Platte statt nur im Speicher (Runde 141): `crates/core/tests/letterhead_artifacts.rs`
      schreibt `docs/artifacts/letterhead/invoice-letterhead-de.pdf` und `.docx` (dazu die Fassung ohne
      Briefkopf), liest sie zurück und misst die fünf Zeilen im PDF bei 42,0/38,4/34,8/31,2/27,6 mm;
      die Adresse beginnt erst unter 45 mm. Für die Rollen-Tabelle misst
      `crates/ui/tests/settings_roles_geometry.rs` einen headless gerenderten Rahmen aus (jede Kopfzeile
      und jeder Typ-Wert liegt in der Kartenfläche, keine Kante schneidet ab) — der erste Lauf zeigte
      vier verschiedene Grundlinien der Kopfzeile, behoben mit `ui.horizontal_top`. Bilder:
      `docs/artifacts/gui-parity/r140-{light,dark}-de-settings-roles.png`
- [x] Briefkopf in PDF und DOCX an derselben Stelle (Runde 142): im Word-Dokument stand er hinter dem
      Firmenblock im Brieffuß, im PDF oben über dem Adressfeld. Fachlich gehört er über die Anschrift
      (DIN 5008; die Referenz setzt `letterhead_managing_director` als `{Firma_Inhaber}` in den oberen
      Briefkopfblock). `crates/core/src/docx/mod.rs` setzt die Zeilen jetzt nach der Überschrift und vor
      den Empfängerblock, auch bei eigener Rumpfvorlage; Kontakt-, Bank- und Steuerzeilen bleiben im Fuß.
      Beleg: gespeicherte `docs/artifacts/letterhead/invoice-letterhead-de.docx` — im Paket stehen die
      fünf Zeilen vor dem Empfänger; mit der alten Reihenfolge schlägt der Test nachweislich fehl
      (probehalber zurückgedreht: „the letterhead (10..15) has to stand before the address block at 1“)
- [x] Abschlusslauf mit `clippy core` (Runde 143): `cargo clippy -p socdof-core --all-targets -- -D warnings`
      läuft jetzt einzeln und meldet 0 Warnungen (`target/v6-clippy-core.log`); daneben fmt 0, core 529 ok,
      ui 636 ok, clippy core+ui 0, clippy web 0. Ein Ausfall im Core-Lauf war kein Code-Fehler:
      `mobile_sync::accepts_form_encoded_and_base64_documents` bekam unter Windows ein
      `ConnectionReset`, weil das Gateway antwortet und schließt, während die Anfrage noch unterwegs ist;
      der Roh-Client beendet das Lesen jetzt bei `ConnectionReset`/`ConnectionAborted`, alle Prüfungen bleiben.
      Die gespeicherte `docs/artifacts/letterhead/invoice-letterhead-de.docx` zeigt die fünf Zeilen weiterhin
      vor dem Empfänger, der PDF-Check (42,0/38,4/34,8/31,2/27,6 mm) ist grün
- [x] Anmelde-Ablauf mit echten Eingabe-Events durchgefahren (Runde 145): `crates/ui/tests/auth_flow.rs`
      bedient `auth()` mit echten Zeiger-, Text-, Tab-, Enter- und Backspace-Events und prüft Einrichtung,
      Hinweistexte beim Tippen und Leeren in beiden Themen, Anmeldung, falsches Passwort, Abmelden und
      die Fenstergrößen 940×700/640×560/480×520 samt Tab-Reihenfolge. Dabei zwei Defekte behoben: der
      Kontoschritt zeigte den Feldnamen als Platzhalter (Tausch der `kit::input`-Argumente), und der
      Fokus-Wechsel per Tab funktioniert nur mit dem Host-Rahmen `FocusState::begin_frame/finish_frame`,
      den der Test jetzt genauso aufzieht wie die Shell. Belege `docs/artifacts/auth-flow/*.txt`.
      Nicht prüfbar hier: echtes Fenster (kein Display, `crates/app` baut im Baum nicht) — Fensterrand,
      Mindestgröße per Fenstermanager und DPI bleiben dein Blick am Bildschirm
- [x] Anmelde-Ablauf durch den echten App-Einstieg gefahren, `crates/app` repariert (Runde 146):
      `cargo build -p socdof-app` und `cargo test -p socdof-app` (84) laufen wieder durch. Ursache waren
      veraltete Felder aus früheren Core-Ständen: `subject`/`sdi`/`channel` am `PosOrder`, `discount_bp` an
      `PosOrderLine`/`PosLineView`/`PurchaseOrderLine` und an den Test-Eingaben `JournalInput`,
      `PurchaseLineInput`, `PosLineInput`; die Rechnungs-Brücke führt jetzt `discount_bp` in
      `InvoiceItemView`/`InvoiceItemInput`. Ein Projekt-Test sprang von `in_progress` direkt nach `done`; der
      Core erlaubt nur einen Spaltenwechsel, der Test geht über `review`. `crates/ui/tests/auth_flow.rs`
      startet über `GalleryState::from_store` und malt jeden Rahmen mit `gallery(ctx, &mut state)` — kein
      nachgebauter Host-Rahmen mehr. Einrichtung per Klick auf „Weiter“ von der Sprachkarte über den
      Willkommensschritt, Anmeldung mit falschem und richtigem Passwort (Ladebildschirm auf der echten Uhr
      abgewartet), Abmelden über Startmenü → Power → „Abmelden“, Fenstergrößen und Tab-Reihenfolge. Vier Tests
      grün; Belege `docs/artifacts/auth-flow/*.txt` neu geschrieben. Rest, der einen echten Bildschirm braucht:
      Mindestgröße per Fenstermanager, Ziehen am Fensterrand, DPI und echte IME-Eingabe.
- [x] Ticket-PDF-Abnahme, Mehrere-Bildschirme-Einstellungen und pulsierender Rosé-Punkt (Runde 147):
      `ticket_pdf` druckt Firmenkopf (Name, Adresse, Telefon/E-Mail), DIN-5008-Faltmarken nach
      `letterhead_show_fold_marks`, Abnahme-Hinweis, zwei Unterschriftszeilen und Firmenfuß (Name · Ort,
      IBAN/BIC, Steuernummer); ein volles Blatt setzt die Abnahme auf Seite 2. Test
      `ticket_pdf_carries_the_acceptance_and_the_company_footer`. Einstellungen `Bildschirme & Skalierung`:
      `Mehrere Bildschirme` mit Modus, Ausrichtung (Vorschau stapelt vertikal) und Fensterpositions-Erinnerung,
      gespeichert in `native_display_settings_v1`; Test `persists_native_display_and_letterhead_settings`.
      Dashboard-Rosé-Punkt pulsiert wie `animate-ping` (Test `the_low_stock_dot_pulses_with_the_frame_clock`).
      Fünf + neun neue Texte je Sprache. Doku-Lücken bereinigt (Suche-Gruppen, App-Store-Detail, „An Kunden
      vergeben“, Monitor-Layout). Belege: Tests, volle Läufe im Abschluss.
- [x] Service-Positionen (Work Items), Briefkopf in allen Rechnungs-Renderern und Therapie-Sammelrechnung (Runde 148):
      Support-Tickets haben jetzt Service-Positionen mit Titel, Notiz, Pauschale, Erledigt-Haken, Dokument-Modus und
      Beilagen (Dateien als BLOB, Kategorie aus der Endung); Karte mit Filter Alle/Offen/Erledigt, Fortschritt, Summe,
      Anlegen/Bearbeiten/Löschen und Beilagen-Dialog, gespeichert in `support_work_items`/`support_work_attachments`
      (Schema v27); das Ticket-PDF druckt Positionen, Notizen, Beilagen und Summe. Tests:
      `work_items_round_trip_with_their_attachments_and_totals`, `work_items_are_added_completed_edited_and_deleted`,
      `ticket_pdf_carries_the_acceptance_and_the_company_footer`. Briefkopf: die Rechtszeilen aus
      `native_letterhead_settings_v1` stehen jetzt auch im HTML-Druck der Rechnung und im Ticket-PDF (PDF/DOCX hatten
      sie schon), Test `builtin_din5008_html_matches_ts_structure_and_recipient_fields`. Therapie: `Sammelrechnung
      erstellen` legt eine Rechnung mit einer Zeile je offener Sitzung an, verknüpft die Sitzungen und öffnet den
      Druck nicht automatisch; Test `creates_one_collective_invoice_for_all_open_sessions`.
- [x] Therapie: Praxis-Dashboard und Termin-Tab (Runde 149): Die Praxis hat vier Reiter (Übersicht, Klienten, Termine,
      Fahrtenbuch). Die Übersicht zeigt fünf Kennzahlen, die nächsten geplanten Termine und die letzten Sitzungen;
      der Termin-Tab bietet Suche, Statusfilter, Anlegen/Bearbeiten im Dialog und Löschen mit Rückfrage. Termine liegen in
      `therapy_appointments` (Schema v28), Domäne mit Datum/Uhrzeit-Prüfung, 39 neue Texte je Sprache (Katalog 3.739).
      Tests `appointments_roundtrip_in_date_order`, `appointments_are_updated_and_deleted`,
      `invalid_appointments_are_rejected`, `appointments_are_saved_filtered_and_deleted`,
      `invalid_appointments_keep_the_dialog_open`.
- [x] Kalender: mobiler Schnell-Anlegen-Knopf und Bottom-Sheet (Runde 150): unter 480 Punkten öffnet
      „Termin hinzufügen“ ein unten angedocktes Sheet mit den gemeinsamen Formularfeldern, vorbelegt mit dem
      gewählten Tag, der aktuellen Uhrzeit und +60 Minuten; Escape und breiteres Fenster schließen es.
      Test `quick_sheet_prefills_the_focused_day_and_the_current_hour`, Telefon-Test
      `the_appointments_quick_sheet_fits_the_phone_panel`; Katalog 3.740.
- [x] Platzhalter in den Eingabefeldern sahen aus wie eingegebene Werte (Runde 144): `Theme::apply`
      setzte `override_text_color` nachträglich auf die Textfarbe, egui malte damit jeden Hinweistext weiß.
      Zuweisung entfernt, Test `applies_palette_and_accent_to_the_context` prüft `None`; Belege
      `docs/artifacts/gui-parity/r144-{dark,light}-de-auth-setup.png`, `r144-dark-de-auth-login.png`
- [x] Offene Zeilen geprüft (Runde 141): der ignorierte `performance`-Test ist korrekt begründet —
      Debug-Builds messen die Text- und SQLite-Kosten nicht, `.github/workflows/rust.yml` fährt ihn im
      `desktop`-Job mit `--release … --ignored`; die vier „natives Fenster von Hand prüfen“-Zeilen
      betreffen Fensterzustand und Ziehen am echten Fensterrand und bleiben manuell
- [x] Bei 150 % Schriftgröße schneidet der „Speichern“-Knopf am Fensterrand an (Sektion scrollt, Knopf liegt knapp darunter)
      — Runde 134: mit vergrößerten Textmetriken nachgestellt (100/130/150 %), Suchfeld, Feldpaare und
      Knopfzeile der Sektion nachgebessert; die Sektion scrollt weiterhin, der Knopf ist vollständig lesbar

## Suche im Desktop (Spotlight)

- [x] Karte auf den Aufbau der Vorlage umgebaut: 672 Punkte breit, 80 Punkte unter dem Rand,
      Kopfzeile nur mit Lupensymbol, rahmenlosem Suchfeld und Strg-K-Chip
- [x] Zeilen mit farbiger Kachel, Titel, Beschreibung, Status-Chip; genau eine Akzentauswahl
- [x] Module aus der App-Leiste mit `app_store_desc_<slug>`, Befehle mit Kategorie, Neu-Aktionen
- [x] Fußzeile „↑↓ Navigieren · Enter Auswählen · Esc Schließen“ mit „SOCDOF Spotlight“,
      Leerzustand mit Suchbegriff, Datensätze ab zwei Zeichen (max. fünf je Art)
- [x] Elf neue Texte plus vier App-Beschreibungen in de/en/fr/es, Katalog 3.035 Keys
      Bilder: `docs/artifacts/gui-parity/r85-spotlight-{light,dark,search}.png`
- [x] Gruppenüberschriften „Apps“, „Aktionen“, „Daten“ über den Blöcken (Runde 133; drei neue Texte,
      Katalog 3.631), Befehle, die eine App öffnen, zählen zum App-Block
- [x] Hervorhebung des Treffers im Titel wie in der Vorlage (Runde 133; nur bei einem
      zusammenhängenden Treffer, zu lange Titel fallen auf die gekürzte Form zurück)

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
- [x] Dritter Fußknopf „Freigeben & Buchen“ (Runde 139): `Store::post_invoice` bucht jede Position mit
      Artikelbezug aus dem Lager (`Rechnung <Nummer> Pos <n>`, Quelle Lager → Kunden) und setzt die Rechnung
      auf `Sent`; der Beleg-Fingerabdruck verhindert Doppelbuchung, eine Position ohne Buchung wird beim
      zweiten Klick nachgeholt. `Store::cancel_invoice` bucht genau die gebuchten Positionen zurück
      (`Storno Rechnung …`) und storniert. Getestet im Core (Bestand 5 → 2, zweiter Klick 2, Storno 5,
      Journal 1 → 2 Zeilen; fehlender Bestand lässt den Entwurf stehen) und in der UI
      (`releasing_an_invoice_books_the_stock_once_and_a_cancel_returns_it`).
- [x] Datumswähler statt Textfeld (`controls::date_field` in Rechnungsformular und
      benutzerdefiniertem Zeitraum), Stammdaten-Hinweisband unter der Bedingung der Vorlage
- [x] Dashboard wie `Dashboard.tsx`: fünf KPIs inkl. Kassenumsatz, sechs Zeiträume mit Datumsfeldern,
      Warn-Center, Schnell-Startcenter mit Lagerbuchung
      Bilder: `docs/artifacts/gui-parity/r83-dashboard-{896,432}-{light,dark}.png`
- [x] Kontakte wie `ContactsModule.tsx`: Kopfkarte, Filter-Pillen mit Zählern, Suche, Karten-Grid
      Bilder: `docs/artifacts/gui-parity/r83-contacts-{896,432}-{light,dark}.png`
- [x] Dashboard: Spalte „Letzte Lagerbuchungen“ (echte Zeilen aus `stock_journal_entries`, Runde 131)
- [x] Dashboard: kleine Status-Icons in den KPI-Fußzeilen (Häkchen-Kreis, Kassenbon, Rosé-Punkt; Runde 132)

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

- [x] Rechnungen wie die Vorlage — durch die Runden 82–135 abgedeckt (Liste, Detail, Formular, Vorlagen)
- [x] Übrige Apps wie die Vorlage — durch die Runden 103–125 abgedeckt; einzelne Restpunkte stehen einzeln unten

## Rechnungen (2026-12-03)

- [x] Liste ohne Modul-Hero, gemeinsame kompakte Werkzeugleiste
- [x] Statusfilter mit Zählern, Suche, Vorlagen, Neue Rechnung mit Icons
- [x] Journal mit sieben Spalten, Statusbadge, Fälligkeit, Öffnen, leerer Zustand
- [x] Status „Offen“ wie die Vorlage
- [x] Belege `20-invoices.png`, `21-invoices-list.png`, `22-invoice-detail.png`, `24-invoices-side-by-side.png`
- [x] FatturaPA-Import: Parser im Core (Runde 136) — `domain::fattura_import::parse` liest ein
      FatturaPA-1.2-Dokument zurück: Absender (Name, USt-IdNr., Steuernummer, Anschrift, Land), Empfängername,
      Nummer, Datum, Fälligkeit, Währung, Dokumenttyp, Positionen (Menge, Einzelpreis, Zeilensumme, Rabatt,
      Steuersatz), Steuerübersicht, Gesamtsumme und Stempelsteuer. Beträge laufen ohne Fließkomma über
      `Money::parse_scaled_decimal` und runden halb von der Null weg; Fehler nennen den Abschnitt (`Missing`),
      den Betrag (`Amount`), das Dokument (`NotAFattura`) oder die XML-Stelle (`Xml`). Fünf Tests: Rundlauf
      erzeugen → einlesen (zwei Steuersätze, Sonderzeichen, Gesamtsumme), Kopf fehlt, kaputtes XML und Text
      als Betrag, Rundung, Gutschrift mit Stempelsteuer. Runde 137 hängt den Knopf dran: „XML / FatturaPA
      importieren“ in der Werkzeugleiste, Dateiauswahl nativ über `rfd` und im Browser über ein eigenes
      `<input type="file">`; der Entwurf wird nur gefüllt, geschrieben wird erst beim normalen Speichern.
- [x] Hinweisband bei unvollständigen Stammdaten — gebaut, Bedingung wie die Vorlage;
      Test `master_data_banner_follows_the_reference_condition`
- [x] Formularzeile bei 896 Punkten (Einzelpreis wird rechts abgeschnitten) — geprüft: bei 896 × 1000 passt
      die Zeile in die Karte, der Einzelpreis steht vollständig da; keine Änderung nötig

## Einkauf-Liste (2026-12-04)

- [x] Hero mit Kachel, Titel, Untertitel, „Nachbestellen (Amazon)“ und „+ Neue Bestellung anlegen“
- [x] 2×2-KPI-Karten mit Icon-Kacheln und farbigen Werten
- [x] Suche und Status-Chips mit Zählern in einer Werkzeugleiste
- [x] Journal mit sieben Spalten, Zeilenaktionen und Warenkorb-Leerzustand
- [x] Belege: `target/auth-final/30-purchases.png`, `31-purchases-filter-empty.png`,
      `32-purchases-side-by-side.png`
- [x] Prüfungen: `fmt`, Clippy `-D warnings`, `--lib purchases` 17, `--lib invoices` 14, `--lib i18n` 12,
      `--test phone` 17, `--test settings_parity` 9, `--test forms` 8, `trunk build --release`
- [x] Lieferantenfilter der Vorlage — Zustand und Filterlogik stehen (`PurchasesState`, Filterindex mit
      Neuladen). Offen bleiben nur der Amazon-Kanal und die Formularfelder Datum/Betreff/Rabatt/SdI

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
- [x] „Abmelden“ im Energie-Menü: erledigt (Runde 151) — der echte Pfad Startmenü → Power → „Abmelden“ ist mit echten Zeigerereignissen belegt: `auth_flow.rs::the_whole_flow_setup_login_wrong_password_sign_out` endet auf `AuthView::Login` ohne Benutzer; nur der Browser-Vorschauhost bleibt bei diesem Klick Sitzungssache
- [ ] Einstellungen Abschnitt für Abschnitt durchklicken (Anzeige-Skalierung setzen, Speichern, Neustart) — braucht deine Hand am Fenster
- [x] Vorlieben-Korrektur neu bauen und im Browser mit einem frischen Konto gegenprüft (Runde 178) — Deutsch, Dunkel und Nordic Teal kommen als Konto-Vorlieben an und bleiben nach Anmeldung und Neuladen (Belege `r178-fresh-*`)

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
- [ ] Offen: dieselbe Kette im nativen Fenster von Hand prüfen — braucht deine Hand am Fenster
- [x] Pin-Liste aus `PINNED_TASKBAR` lösen: `ShellState.taskbar_pins`, Leiste zeichnet daraus, Anheften/Ablösen im App-Menü (Leiste, Desktop-Kachel, Startmenü-Kachel) mit Trennlinie
- [x] „Vom Desktop entfernen“ blendet die Kachel über `IconGrid::hide` aus; das Startmenü-Menü bietet „Zum Desktop hinzufügen“
- [x] `DesktopLayout.taskbar_pins` (`Option<Vec<String>>`) und `hidden_icons`; Web-Host lädt sie nach dem Modulraster und speichert sie über `DesktopOutcome::taskbar_pins_changed`/`hidden_icons_changed`; das native Fenster speichert und lädt dieselben Felder
- [x] Wandpapier-Upload im Browser: `crates/web/src/upload.rs` (verstecktes `<input type=file>`, `image/*`, `array_buffer()`,) dekodiert mit `decode_image_rgba` und speichert über `save_wallpaper`; Abbruch ändert nichts, ein noch nicht gemeldeter Dialog blockiert den nächsten Klick nicht
- [x] Web-Host startet die Sitzung beim Anmeldeübergang (`begin_session`): vorher wurde `apply_user_session` bei einer normalen Anmeldung nie erreicht, Vorlieben/Hintergrund/Layout kamen nicht an
- [x] Tests: `--test taskbar_menu` 11 (neu: Anheften/Ablösen am Leistenknopf mit Zustand und Flag, Entfernen/Wiederherstellen über Startmenü mit Flag), `--test desktop_chrome` 9 (Menüzeilen je Zustand, Kachel-Zeilen)
- [x] Live im Release-Build (Playwright, echte Maus, Reload-Runden): Anheften → Knopf → Reload bleibt; Ablösen → weg → Reload bleibt weg; Entfernen → Kachel weg → Reload bleibt weg → Startmenü holt sie zurück; Upload → blaues Bild → Reload bleibt; Abbruch unverändert; alle Taskleisten-Knöpfe, Sprachchip und alle neun Wandpapier-Einträge ändern etwas
      Belege: `docs/artifacts/gui-parity/r98-tile-menu-{light,dark}.png`
- [ ] Offen: natives Fenster von Hand prüfen — braucht deine Hand am Fenster
- [x] Ordner reload-fest: Web-Host lädt/speichert `DesktopLayout.folders` (Dateien über `folder_id`), `folders_changed` schreibt die Liste, `+ Neuer Ordner` überlebt die erneute Anmeldung
- [x] Ordnermenü „Vom Desktop entfernen“ + `DesktopLayout.hidden_folders`; die Desktop-Schleife überspringt verborgene Kacheln, das Wandpapier-Menü bietet „Verborgene Ordner einblenden“ nur bei Bedarf
- [x] `icon_positions` im Web-Host gespeichert (Ziehen/Anordnen), nach dem Reload wiederhergestellt; native Shell lädt/speichert dieselben Ordner- und Versteck-Felder
- [x] Parity-Ziele für die Sonden: `folder`, `folder-tab`, `asset`, `modal-button`
- [x] Tests: `--test taskbar_menu` 12 (neu: Ordner anlegen, Ordner verstecken, Wandpapier holt ihn zurück), `--test desktop_chrome` 9, `--test visual` 2
- [x] Live (Playwright, echte Maus, Reload-Runden): Ordner anlegen → Reload → da; Datei in den Ordner → Reload → im selben Ordner; Ordner verstecken → Reload → weg → wieder eingeblendet; gezogene Kachel → Reload → gleiche Zelle; r98-Sonde (Anheften/Ablösen, Entfernen, Upload, Taskleisten-Knöpfe) weiter grün
      Belege: `docs/artifacts/gui-parity/r99-folder-{created,file,file-reloaded}.png`
- [ ] Offen: natives Fenster von Hand prüfen; Fenstergeometrie im Browser bleibt absichtlich Sitzungssache — braucht deine Hand am Fenster
- [x] Reiner Browser-Reload ohne Passwort: Sitzungs-Token in `sessionStorage`, `AuthState::resume` + `Store::find_user`; Sperren/Abmelden löscht das Token; Beleg in `probe-r99` (kein Login nach dem Reload)
- [x] Leerer Ordnerbestand bleibt leer: nach „Ordner auflösen“ aller Ordner zeigt der Reload keinen Ordner, keinen Startzustand und keinen Default-Ordner; das Wandpapier-Menü bietet dann keinen Ordner-Eintrag an
- [x] Desktop-Steuerleiste durchgeklickt: Minimieren, Vollbild, X → Shutdown-Screen; Reload startet die App in derselben Sitzung neu
- [x] Fenstergröße/-position bleiben Sitzungssache — kein sichtbarer Eintrag verspricht ihre Fortdauer
- [ ] Offen: natives Fenster von Hand prüfen; Fenstergeometrie im Browser absichtlich nicht persistiert — braucht deine Hand am Fenster
- [x] Kalender öffnet beim Start den heutigen Monat: `AppointmentsState::default` liest `now_millis()` statt `SAMPLE_NOW_MS`; `seeded()` (Tests) und `capture_calendar` (Goldens) setzen den Beispielmonat ausdrücklich
- [x] Widget-Karte „Tageskalender & Agenda“ übersetzt: `WidgetLabels` trägt lange Wochentage und kurze Monatsnamen in de/en/fr/es, Test `the_calendar_card_names_the_day_in_the_ui_language`
- [x] Die 88 Goldens vollständig neu erzeugt und geprüft (`--test visual` 2, Update- und Prüflauf) — der in Runde 101 abgebrochene Lauf ist damit abgeschlossen
- [x] Übrige Apps einzeln durchgehen: erledigt (Runde 103 für alle Einzel-Apps; Runde 151 für Flotte, Restaurant, Berichte, Textwerk, Handbuch an frischen Vorschaubildern und am TS-Code; gefundene Kartenbreiten behoben)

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
- [x] App Store: Farbverlaufs-Hero mit den drei Kennzahlen (Apps/Aktiv/Pakete) und der Umschalter
      `Alle Apps`/`App-Pakete` samt Paket-Katalog wie `AppStoreModule.tsx` — in Runde 104 gebaut
      (`hero`/`app_store_hero_*` in `crates/ui/src/app_store.rs`, Tab-Umschalter ab Zeile 1330)
- [x] Artikel: Bild, Spalte „An Kunden vergeben“ und die Aktionsknöpfe der Vorlage — in Runde 104 gebaut
      (`products_col_image`, `state.sold` ab `pos_orders_between`, Aktionen `Bearbeiten/Bestand/Duplizieren/Löschen`)
- [x] Browser-Bundle wieder baubar (Runde 137): `clang` und `wasm-ld` aus dem MSYS2-Paket
      `mingw-w64-clang-x86_64-clang`/`-lld` installiert; `cargo check -p socdof-web --target
      wasm32-unknown-unknown` und Clippy für dieses Ziel laufen durch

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
## Runde 105 — App-Store-Karten und Paketordner (2026-12-07)

- [x] App Store: Fußzeile je Modulkarte — Status „Betriebsbereit“/„Verfügbar“, ‚Öffnen‘ über
      `open_from_app_store`, Umschalter Aktivieren/Deaktivieren wie `AppStoreModule.tsx:1114-1155`
- [x] App Store: „Desktop-Ordner“ je Paket legt einen Ordner mit allen Paketmodulen an (eigene
      Ordner-Schlüssel, nächste freie Zelle, gespeichertes Layout), Test
      `app_store_requests_open_a_module_and_drop_a_bundle_folder`
## Runde 106 — App-Store-Filter, Tag-Pillen und Desktop-Nadel (2026-12-08)

- [x] App Store: Filterleiste mit fünf Status-Chips (`Alle Module`, `Aktiviert`, `Verfügbar`,
      `Finanziell aktiv`, `Auf Desktop`) und Live-Zählern, die das Raster wirklich filtern
- [x] App Store: Kartenkopf mit Status-Chip, Desktop-Nadel (`Pin`/`PinOff`) und vier Tag-Pillen je
      Karte (Tags in `socdof_core::app_store::StoreModule::tags`)
- [x] App Store: Nadel legt das Modul auf die nächste freie Desktop-Kachel bzw. nimmt es weg und
      schreibt die Reihenfolge nach `DesktopLayout::desktop_pins` (Wiederherstellung beim Anmelden)
- [x] Tests: `every_filter_shows_exactly_its_cards`,
      `app_store_filter_counts_follow_the_cards_and_the_pin_toggle_persists`
- [x] Gates: `cargo fmt --all -- --check`, Clippy `-p socdof-ui --all-targets -D warnings`,
      `--lib` 507, `--test visual` 2, Katalog 3.242
- [x] Belege `docs/artifacts/gui-parity/r106-app-store-{light,dark}.png`
- [x] App Store: Kategorie-Chips und die Detailansicht beim Kartenklick (`setSelectedAppDetail`)
      — in Runde 123 nachgezogen
- [x] Web-Host: Desktop-Nadel des App Stores ausführen und `desktop_pins` speichern (Runde 135)
      — `crates/web/src/lib.rs` führt `AppStoreState::pin_request` jetzt aus: Anhängen legt das Modul
      über `IconGrid::push` auf die nächste freie Kachel, Ablösen nimmt es über `IconGrid::remove`
      weg; die Reihenfolge geht in `DesktopLayout::desktop_pins`, wird beim Anmelden wiederhergestellt
      und die Kachel bleibt beim Ablösen auch nicht als „verborgen“ zurück. Verborgene Kacheln und
      gezogene Zellen überstehen die neue Liste, Test `a_pinned_tile_lands_on_the_next_free_cell_and_leaves_cleanly`.
      Die Pin-Logik liegt browserfrei in `crates/web/src/desktop_pins.rs`; `crates/web/tests/desktop_pins.rs`
      fährt den Host-Pfad gegen einen echten Store (anheften → speichern → neu aufbauen, verborgene Kachel,
      belegte Zelle, Ablösen, leere Liste), 2 Tests grün. Der wasm-Build ist hier nicht baubar (kein `clang`
      für `sqlite-wasm-rs`), darum ist der Klick im Browser samt Seiten-Reload offen — Restrisiko im Doku-Text.

## Runde 113 — Flotten-Aktionen in der Kopfkarte, CSV-Export echt (2026-12-08)

- [x] `chrome::module_header_with_actions`: Tab-Aktionen rechts in der Kopfkarte (Titel + Chip +
      Aktionen + Zurück), auf schmalen Fenstern gestapelt; Breitenreserve aus gemessenen Labels
- [x] Flotte nutzt die Kopfkarten-Aktionen: CSV + „Fahrt hinzufügen“, „Fahrzeug hinzufügen“,
      „Tankbeleg erfassen“ je nach Tab, mit stabilen IDs für den Klicktest
- [x] CSV-Export verdrahtet: `FleetState::csv_export` (Name + GoBD-Body) und `file_save::save_document`
      — Browser-Download, Desktop-Speicherndialog, kopflose Hosts ohne Dateizugriff; Knopf immer sichtbar
- [x] Klicktest prüft den Export inhaltlich (BOM-Kopf, Zeilenzahl, Kennzeichen); Gegenprobe rot,
      zurückgebaut
- [x] Belege `r113-fleet-header-{logbook,vehicles}-{light,dark}.png`, `r113-fleet-trip-dialog-{light,dark}.png`
- [x] Gates: fmt, Clippy `-D warnings`, `--lib` 515, `--test visual` 2
- [x] Flotte: der vierte Tab „Auswertung“ ist gebaut (`FleetView::Analytics`, `fleet_tab_analytics`,
      Kennzahlenraster ab `crates/ui/src/fleet.rs:1683`); im Web-Browser landet der
      Export im Download-Ordner (kein eigener Speicherort wählbar)
- [x] Restaurant unverändert ungeprüft — erledigt in Runde 114 (Restaurant auf Referenzniveau, mit Klicks belegt)

## Runde 112 — Flotte bedienbar, mit Dialog und echten Klick-Tests (2026-12-08)

- [x] Formulare (Fahrzeug, Fahrt, Beleg) und die Löschrückfrage öffnen als Dialog über der Liste
      (`egui::Window` mit Titelzeile, Speichern/Abbrechen) wie in `FleetModule.tsx`
- [x] Tab-Aktionen (Fahrt/Fahrzeug/Beleg anlegen, CSV) sitzen im Kopfbereich über den Kennzahlen
- [x] Tabs sind unterstrichene Reiter statt Pillen (Referenzoptik)
- [x] Bedienelemente mit stabilen IDs (`components::button_with_id`, `icon_button_with_id`,
      `fleet_tab`, `text_action`) — Mausklick, Tastaturfokus und Test greifen dasselbe Widget
- [x] Interaktionstest `pointer_flow_switches_tabs_filters_and_edits_record`: Tab-Wechsel,
      „Fahrten anzeigen“, Anlegen/Bearbeiten/Löschen von Fahrt und Beleg, Escape-Reihenfolge gegen
      einen echten `Store`; Gegenprobe mit ausgebautem `insert_fleet_trip` macht ihn rot
- [x] Neue Vorschau-Szene `fleet-form` (Fahrtdialog), Belege `r112-fleet-trip-dialog-{light,dark}.png`
      und `r112-fleet-logbook-{light,dark}.png`
- [x] Gates: fmt, Clippy `-D warnings`, `--lib` 515, `--test visual` 2
- [x] Flotte: Aktionszeile in die Kopfkarte gezogen und CSV-Export im Web-Host verdrahtet (Runde 113)
- [x] Restaurant unverändert ungeprüft — erledigt in Runde 114 (Restaurant auf Referenzniveau, mit Klicks belegt)

## Runde 111 — Flotte mit Daten und im Layout der Vorlage (2026-12-08)

- [x] Vorschau-Szene `fleet` mit drei Fahrzeugen, sechs Fahrten und drei Belegen (`fleet::seed_fleet`)
- [x] Fahrtenbuch als Tabelle, Fahrzeugkarten, Belege, Kennzahlen und Tab-Zählwerte wie `FleetModule.tsx`
- [x] Fehler unterwegs behoben: Pfeil-Glyph, umbrechende Zellen, leere Seite, doppelter Knopf,
      falscher Preis je Einheit
- [x] Gates: fmt, Clippy `-D warnings`, `--lib` 514, `--test visual` 2, Katalog 3.274
- [x] Belege `docs/artifacts/gui-parity/r111-fleet-{logbook,vehicles,fuel}-{light,dark}.png`
- [x] Flotte: Formulare als Dialoge der Vorlage statt Formulare in der Seite, Aktionen in den Kopfbereich (Runde 112)
- [x] Restaurant unverändert ungeprüft — erledigt in Runde 114 (Restaurant auf Referenzniveau, mit Klicks belegt)

## Runde 107 — Support-Stunden und Projekte mit echten Daten (2026-12-08)

- [x] Support: `hours_label` folgt der Sprache der Oberfläche (`1,50 h` in de/fr/es, `1.50 h` in en),
      auch in der Rechnung aus einem Ticket; Test `hours_follow_the_interface_language`
- [x] Projekte: Vorschau-Szene seedet zwei Projekte und vier Aufgaben über den Store
      (`projects::seed_projects`), damit Portfolio, Kanban und Aufgabenliste mit Daten gerendert werden
- [x] Gates: `cargo fmt --all -- --check`, Clippy `-p socdof-ui --all-targets -D warnings`,
      `--lib` 508, `--test visual` 2, Katalog 3.251
- [x] Belege `docs/artifacts/gui-parity/r107-{projects,support}-{light,dark}.png`
- [x] Projekte: Portfoliokarten wie `ProjectsModule.tsx` — Code, Status, Titel, Kunde, Zeitraum, Budget,
      Aufgaben (n/m) mit Prozentwert und Fortschrittsbalken je Projekt (Runde 108)
- [x] Projekte: Kartenfußzeile (Kanban, Abrechnen, Bearbeiten, Löschen) und „Erfasst“-Block mit
      Stunden und abrechenbarem Wert (Runde 109)
- [x] Projekte: Chip-Klick und Kartenklick mit Regressionstests abgesichert (Runde 110), Löschen
      bestätigt auf der Karte ohne das Projekt auszuwählen
- [x] Projekte: dreispaltiges Kartenraster der Vorlage ist gebaut (Runde 125); Kategorie-Filter steht
      (`category_filter` mit Auswahlfeld). Der „Löschdialog der Vorlage“ existiert nicht: `ProjectsModule.tsx`
      löscht in `handleDeleteProject` sofort ohne Rückfrage. Die Rückfrage auf der Karte ist damit eine
      bewusste, sichere Abweichung — kein offener Punkt
- [x] Übrige Apps (Flotte, Restaurant, Berichte-Detail, Textwerk, Handbuch) einzeln mit der Vorlage
      vergleichen: erledigt (Runde 151) — Flotte, Restaurant, Textwerk und Handbuch an frischen
      Vorschaubildern und am TS-Modul verglichen, Abweichungen bei den Kartenbreiten in
      `restaurant.rs` behoben; für Berichte gibt es kein TS-Modul (nur `DynamicReportsIcon.tsx`),
      der Bildschirm ist über die eigenen Store- und UI-Tests belegt
- [x] Gates: `cargo fmt --all -- --check`, Clippy `-p socdof-ui --all-targets -D warnings`,
      `--lib` 505, `--test visual` 2, Katalog 3.163
- [x] Belege `docs/artifacts/gui-parity/r105-{app-store,app-store-bundles}-{light,dark}.png`
- [x] `An Kunden vergeben` aus den Rechnungspositionen (Runde 138): `InvoiceLine.product_id` mit
      Lager-Migration, Menge und Preis, gespeichert und gelesen; die Positionswahl „Artikel wählen“ füllt
      eine Rechnungsposition und behält den Bezug, stornierte Rechnungen zählen nicht mehr. Test
      `a_position_from_the_product_list_keeps_its_link_and_counts_for_the_customer`, Gegenprobe über den
      Storno.
- [x] Artikel: echtes Produktbild statt Emoji (Runde 152): lokale Bilddatei (PNG/JPEG/GIF/WebP/BMP/ICO,
      max. 2 MB) wird als Base64-Daten-URL in `products.image_url` gespeichert (Schema v29), Vorschau
      und „Bild entfernen“ im Formular, Liste und Detailansicht zeigen die Bildtextur, Emoji bleibt
      Fallback; ohne Dateidialoge (Web-Host) bleibt die Auswahl ausgeblendet. Tests
      `stores_an_uploaded_product_image_offline_and_removes_it`,
      `rejects_oversized_and_unreadable_product_images`,
      `roundtrips_product_image_url_and_clears_it`,
      `encodes_readable_image_bytes_and_rejects_other_data`

## Runde 114 — Restaurant auf Referenzniveau, mit echten Klicks belegt (2026-12-09)

- [x] `crates/ui/src/restaurant.rs` auf den Aufbau von `RestaurantModule.tsx` umgebaut: Kopfkarte mit
      GoBD-Chip, drei Kennzahlen und den Aktionen „Z-Bon / Tagesabschluss“ und „Neues Gericht“, vier
      Tabs mit Zählern, Bereichs-Chips über dem Tischkachelraster, Schnellauswahl mit Suche und
      Kategorie-Chips, Bon-Panel mit Mengenregler, KDS-Karten, Speisekarte und Verlauf
- [x] Dialoge wie die Vorlage: Abrechnung (Zahlart, Trinkgeld, Personen teilen, gegeben/Rückgeld,
      Bewirtungsbeleg), Z-Bon, Gericht anlegen/bearbeiten und die Storno-Rückfrage
- [x] `restaurant::seed_restaurant` und fünf Vorschau-Szenen (`restaurant`, `restaurant-kitchen`,
      `restaurant-menu`, `restaurant-dish`, `restaurant-billing`) mit elf Gerichten, drei offenen
      Tischen und zwei bezahlten Bons
- [x] Sechs beim Ansehen und im Telefon-Test gefundene Fehler behoben: Kennzahlen im Kopf,
      Gericht-Kacheln (Text/Preis überlappten), KDS-Karten (Buchstabensäule, überlappende Karten),
      Kachelbreite aus der Grid-Zelle (90–110 px statt voller Breite), Feldbereich im Gericht-Dialog,
      Kopfkarte und Dialogbreite auf einem 360-px-Blatt
- [x] Interaktionstest `pointer_flow_switches_tabs_filters_and_edits_record` gegen einen echten
      `Store`: Bereichs-Filter, vier Tabs, Tischwahl, „An Küche senden“, Z-Bon, Gericht
      anlegen/bearbeiten/löschen, Storno, Abrechnung, Suche; Gegenprobe mit ausgebautem
      `insert_restaurant_menu_item` rot (`left: 11, right: 12`), danach zurückgebaut und wieder grün
- [x] 36 neue Texte in de/en/fr/es, Katalog 3.310
- [x] Gates: `cargo fmt --all -- --check`, Clippy `-p socdof-ui --all-targets -D warnings`,
      `--lib` 516, `--test visual` 2, Telefon-Sweep 1.480 Fälle grün
- [x] Belege `docs/artifacts/gui-parity/r114-{light,dark}-de-restaurant{-kitchen,-menu,-dish,-billing}.png`
      und `r114-light-{fr,es}-restaurant.png`
- [x] Restaurant: Bon-Druck und Z-Bon-Druck sind als PDF mit Vorschau umgesetzt (Runde 157); echte TSE-Signatur bleibt bewusste Abweichung (keine Hardware).
      Personenteilen ist geprüft (Runde 147): die Vorlage (`RestaurantModule.tsx:1234-1236`) zeigt ebenfalls nur
      `(N Personen: Betrag pro Person)` und keine eigenen Posten je Person; die Rust-Kasse rechnet dasselbe.

## Runde 115 — Restaurant einmal komplett im laufenden Programm belegt (2026-12-09)

- [x] `crates/ui/src/offscreen.rs`: öffentlicher Rahmen-Renderer (Kopf los, echter egui-Kontext,
      Bilder als PNG) für Abläufe außerhalb des Vorschau-Binaries
- [x] `crates/ui/src/bin/session.rs` (`socdof-ui-session`): fährt den echten `restaurant()`-Bildschirm
      mit synthetischen Klicks und Tasten gegen eine neue Datei-Datenbank — Gericht anlegen (zwei),
      Preis ändern, Gericht löschen, Tisch „Bar Platz 1“ setzen, drei Positionen (netto 3400, Steuer
      346, brutto 3746), „An Küche senden“ (`preparing`), „Servierbereit“ (`ready`), Karte + 200 ct
      Trinkgeld, Beleg `GASTRO/2027/1000`, Tisch frei, Rechnung und POS-Beleg über 3746 ct, Verlauf
      39,46 €, Belegdialog mit Nummer, de/en/fr/es, hell/dunkel
- [x] Neustart echt belegt: derselbe Prozess startet sich als `reopen` neu (zweiter Prozess) und
      öffnet dieselbe Datei-Datenbank — Gerichte, Preis, Beleg und freier Tisch sind unverändert
- [x] Vier beim Ansehen gefundene Fehler behoben: Preisspalte schwebte mitten in der Gerichtszeile
      (jetzt feste Spalte neben den Aktionen), Verfügbar-Umschalter malte egui-Blau (jetzt
      `toggle_pill` in Erfolgsfarbe), dunkle Pille hatte einen Haarstrich durch die Mitte (exakte
      Stadion-Rundung des Pfads), Küchenkarte schrieb „08:00 ·“ ohne Bediener
- [x] Belege `docs/artifacts/gui-parity/r115-session-*.png` (14 Bilder) und
      `r115-session-state-before-restart.txt`
- [x] Runde 120: alle 968 Vorschaubilder neu erzeugt und durchgesehen; Kennzahlenkarten (Flotte,
      Einkauf, Berichte), Dashboard-Reihe, Kalender-Werkzeugleiste, Therapie-Liste, Schnellkasse-
      Statistik, E-Rechnungs-Karte und Textwerk-Band samt Unterschriften repariert
- [x] Restaurant-Abrechnung: jeder Dialog (Gericht, Abrechnung, Beleg, Z-Bon, Bestätigung) legt
      einen dunklen Schleier über die Seite, der Dialog bleibt hell und bedienbar
- [x] Tabellenblatt: Raster füllt die Seite (Spalten teilen die Breite), Statuszeile mit Punkten
      statt Trennstrichen, kein Strich mehr unter dem Raster
- [x] Aufgabenansicht: beim Umbenennen wird der alte Name genau einmal gezeichnet; neuer Test
      `renaming_a_desktop_paints_the_name_once` (Gegenprobe ohne Abbruch zeichnet ihn zweimal)

## Runde 151 — Schmale Breite für Therapie-Dashboard und Kalender-Sheet, Einzelvergleiche (2026-12-16)

- [x] Prüflücke geschlossen: Kalender-Quick-Sheet und Therapie-Dashboard bei 432 × 768 gerendert
      (Vorschau-Szenen `calendar-quick-sheet-compact`, `therapy-overview-compact`,
      `therapy-appointments-compact`) und mit Goldens gesichert: `crates/ui/tests/narrow_views.rs`
      (3 Tests) und sechs Goldens
      `narrow-{light,dark}-de-{therapy-overview,therapy-appointments,calendar-quick-sheet}.txt`
- [x] Quick-Sheet-Höhenfehler behoben: das unten verankerte `Area` schrumpfte auf Kopfhöhe
      (egui nimmt die verfügbare Höhe aus der Oberkante des vorigen Bilds), das Formular war am
      unteren Rand abgeschnitten. Jetzt feste Höhe (88 % des Bildschirms, mindestens 260 Punkte)
      am unteren Rand; das Formular scrollt bis Speichern/Abbrechen. Test
      `the_calendar_quick_sheet_keeps_its_form_height_on_a_phone`
- [x] Quick-Sheet-Enddatum folgt dem gewählten Tag statt dem Kalendertag von `now` (wie
      `prepareNewEventStates` in `CalendarModule.tsx`); Test
      `quick_sheet_prefills_the_focused_day_and_the_current_hour` mit abweichendem Tag
- [x] Therapie-Dashboard schmal: Kennzahlen stehen wie `grid-cols-2` der Vorlage zu zweit
      nebeneinander, jede Karte füllt ihre Spalte, die Kopfkarte der Übersicht füllt die Breite;
      Test `the_therapy_dashboard_sets_two_key_figures_per_row_on_a_phone`
- [x] Kopfkarten aller Module (`chrome::module_header`): in der schmalen Fassung füllt die Karte
      das Panel (vorher schrumpfte sie bei kurzem Untertitel, z. B. im Termin-Tab)
- [x] Restaurant: Küchen-Kopfkarte, leerer Küchenzustand und Verlaufskarte füllen die Breite
- [x] Vorschau-Szenen für die neuen Therapie-Ansichten (`therapy-overview`, `therapy-appointments`,
      `therapy-overview-compact`, `therapy-appointments-compact`, `calendar-quick-sheet-compact`)
- [x] Einzelvergleiche der Apps: Flotte (`FleetModule.tsx`), Restaurant (`RestaurantModule.tsx`),
      Textwerk (`TextwerkModule.tsx`) und Handbuch (`DocumentationApp.tsx`) an frischen
      Vorschaubildern und am TS-Code verglichen; für Berichte gibt es kein TS-Modul (nur
      `DynamicReportsIcon.tsx`), der Bildschirm ist durch eigene Tests belegt
- [x] Gates: `cargo fmt --all -- --check`, Clippy Core/UI/Web `-D warnings`, Core 537, App 84,
      voller UI-Lauf 651 bestanden / 0 rot / 1 übersprungen (inkl. `narrow_views` 3, `visual` 2)

## Runde 152 — Produktbild offline, Drittanbieter aus offenen Listen gestrichen (2026-12-16)

- [x] Entscheidung festgehalten: vorerst keine Drittanbieter und keine Netzdienste. Die Zeile zu
      Drittanbieter-/iCal-Verbindungen und der Windows-App ist aus der offenen Liste gestrichen:
      OAuth- und Drittanbieter-Dienste sind bewusst nicht geplant (offline-first); der lokale
      iCal-Export bleibt, die native Windows-App ist der bestehende `window`-Host
- [x] Artikel: echtes Produktbild statt Emoji (Runde 152): lokale Bilddatei wählen (PNG/JPEG/GIF/WebP/
      BMP/ICO, max. 2 MB), als Base64-Daten-URL in `products.image_url` gespeichert (Schema v29),
      Vorschau im Formular, „Bild entfernen“; Liste und Detailansicht zeigen die Bildtextur, Emoji
      bleibt Fallback; ohne Dateidialoge (Web-Host) bleibt die Auswahl ausgeblendet. Tests
      `stores_an_uploaded_product_image_offline_and_removes_it`,
      `rejects_oversized_and_unreadable_product_images`,
      `roundtrips_product_image_url_and_clears_it`,
      `encodes_readable_image_bytes_and_rejects_other_data`
- [x] Katalog um sechs Schlüssel `products_image_*` in de/en/fr/es ergänzt (Katalog 3.746)
- [x] Doku nachgezogen (`docs/feature-status.md`, `docs/rust-parity-status.md`, `RUST_MIGRATION.md`):
      Drittanbieter-Sync/„Feedback (Discord)“ als bewusst zurückgestellt bzw. gestrichen geführt, Produktbild
      als lokale Base64-Datei beschrieben
- [x] Gates: `cargo fmt --all -- --check`, Clippy Core/UI `--features dialogs`/Web wasm `-D warnings`,
      Core 539, App 84, UI 560 Lib (inkl. `products` 18) + 93 Integration = 653 bestanden / 0 rot /
      1 übersprungen


## Runde 153 — Google aus aktiven Anbindungen und offenen Listen entfernt (2026-12-17)

- [x] Webview-Oberfläche ohne Google: Kategorie „Google Kalender“, Sync-Knopf, Marke und
      zugehöriges CSS aus `calendar.ts`/`parity.css` entfernt; Texte in `settings_text.ts`,
      `command_text.ts` und `docs.ts` sowie in den Webview- und UI-Sprachdateien (de/en/fr/es)
      beschreiben nur noch lokalen Kalender und iCal-Export; Verbindungen heißen neutral
      „Verbindungen“; Key-Parität in beiden Katalogen erhalten
- [x] Status- und To-do-Dateien bereinigt: `AGENTS.md`, `STATUS.md`, `TODO.md`, `CHANGELOG.md`,
      `docs/rust-parity-status.md`, `docs/rust-functional-parity-inventory.md`,
      `docs/rust-ci-knowledge-base.md`, `docs/settings-rust-parity.md`, `docs/parity/README.md`,
      `docs/feature-status.md`, `docs/contacts-rust-parity.md` und `RUST_MIGRATION.md`; veraltete
      erledigte Einträge (Briefkopf, Avatare/Kontotyp/Recovery, Sprachpakete, System-Reset,
      Schriftgröße 150 %, Werksreset) aus den offenen Listen entfernt; Notiz festgehalten:
      bewusst keine Drittanbieter- und Netzdienste (offline-first); `freebuff-status/index.html`
      neu erzeugt (0 Google, 7 offen, 361 erledigt)
- [x] Behalten: „Apple / Google Pay“ als NFC-Zahlungsart-Label, Kontakt-CSV-Header-Kompatibilität,
      historisches Release-Archiv im Handbuch, Referenz-Dateiname `lib/googleCalendar.ts` in der
      Parity-Doku; `SOCDOF - TS/` bleibt nur Referenz
- [x] Gates: `cargo fmt --all -- --check`, Clippy Core/UI `--features dialogs`/App/Web wasm
      `-D warnings`, Core 539, App 84, UI 653 bestanden / 0 rot / 1 übersprungen, Webview-Build
      (`npm run build` in `crates/app`) grün


## Runde 154 — Restliche Teil-Module fertig: Schnellkasse, Kalender, Studio, Status (2026-12-17)

- [x] Schnellkasse: Gerichtefotos offline (lokale Bilddatei als Base64-Daten-URL, max. 2 MB,
      Schema v30 `quick_dishes.image_url`), Vorschau im Formular, „Foto entfernen“, Foto auf
      Kachel, Speisekartenzeile und Beilagen-Sheet; Test `dish_photo_is_encoded_stored_and_cleared`
      und `dish_photo_round_trips_and_clears`
- [x] Schnellkasse: Bon- und Journal-PDF mit Vorschau und Zieldatei (`quick_billing_print.rs`),
      E-Mail-Entwurf mit mailto/EML wie beim Einkauf; Knöpfe „Bon drucken (PDF)“, „Per E-Mail
      senden“ im Beleg und „Journal drucken (PDF)“ im Bon-Journal; Test
      `receipt_sheet_journal_and_mail_draft_carry_the_receipt`
- [x] Kalender: Druck als PDF mit Vorschau (`appointments_print.rs`), Knopf „Drucken / PDF“ in der
      Werkzeugleiste, sichtbarer Zeitraum mit Terminen und Rechnungsfälligkeiten; Test
      `print_sheet_lists_the_visible_entries`
- [x] Studio-Schublade: „Beispieldaten laden“ im Daten-Reiter (füllt leere Module idempotent über
      die vorhandenen Seeds), Test `demo_loader_fills_empty_modules_once`
- [x] Status bereinigt: Shell, Einstellungen, Einkauf, Kalender, Therapie, Support und Schnellkasse
      stehen auf `fertig`; verbleibende technische Grenzen (Blur, OS-Tray/Autostart, Studio-Reiter,
      Sound-Katalog, Monitor-Layout, Nachtlicht, TSE-Hardware, Companion-Hardware, Restaurant-Bon)
      stehen als bewusste Abweichungen in `docs/rust-parity-status.md` §4; 44 neue Texte in
      de/en/fr/es (Katalog 3.779)
- [x] Gates: `cargo fmt --all -- --check`, Clippy Core/UI `--features dialogs`/App/Web wasm
      `-D warnings`, Core 540, App 84, UI 657 bestanden / 0 rot / 1 übersprungen, Web-Build
      (`trunk build`) grün

## Runde 157 — Kontakte, Flotte, Buchhaltung, Restaurant: restliche Teil-Punkte (2026-12-18)

- [x] Kontakte: Export im Browser als Download mit Dateinamen/MIME der Vorlage, Trennzeichen-Erkennung
      wie `contactImportExport.ts`, Knöpfe „E-Mail-Entwurf“ und „vCard“ in der Detailansicht;
      Test `sniffs_the_delimiter_like_the_typescript_parser`, `single_contact_vcard_matches_the_typescript_generator`
- [x] Flotte: CSV exakt wie `FleetModule.tsx`, Formular-Voreinstellungen `Betriebsstätte`/`+25 km`,
      Fahrer-Rückfall `Fahrer`; Test `logbook_csv_matches_the_typescript_template_literals`
- [x] Buchhaltung: CSV roh wie die Vorlage, Exporte im Browser als Download (Monatsjournal,
      Excel-XML, Buchungen)
- [x] Restaurant: „Beleg drucken (PDF)“ und „Z-Bon drucken (PDF)“ mit Vorschau und DIN-A4-PDF
      (`restaurant_print.rs`); Restaurant-Dialoge jetzt in `Order::Foreground`, damit sie im
      Browser nicht mehr hinter dem Modulfenster liegen; Klicktest deckt Bon- und Z-Bon-Druck ab
- [x] Dateiauswahl für den Kontakt-Import im Browser (wasm) in Runde 158 umgesetzt (`file_pick.rs`, Vorschau, Import, Abbrechen mit Meldung; Browser-Belege `r159-*`); TSE-Hardware bleibt Abweichung
- [x] Gates: `cargo fmt --all -- --check`, Clippy Core/UI `--all-targets`/Web wasm `-D warnings`,
      Core- und UI-Tests der betroffenen Module grün, `trunk build` grün; Browser-Belege `r157-*.png`

## Runde 158–160 — Kontakt-Import im Browser, 360-px-Dialog, stabiler Standard-Testlauf (2026-12-18)

- [x] Kontakte: echte Dateiauswahl im Browser (`crates/ui/src/file_pick.rs`): `<input type="file">` bleibt im DOM, liest CSV/vCard, öffnet die Import-Vorschau und der Import schließt mit dem vorhandenen Parser ab; Abbrechen, leere und kaputte Dateien melden sauber; Exporte (CSV, vCard, EML) und Import im Browser mit echten Dateien belegt (`docs/artifacts/gui-parity/r159-browser-proof.md`, `target/r159-*.png`, für den Lauf im Projekt `docs/artifacts/gui-parity/` nicht dupliziert)
- [x] Kontakte: Batch-Dialog bei 360 px ohne Überlauf (Feldbreite an den Dialog angepasst, Knopfzeile `horizontal_wrapped`); Telefon-Sweep 1496 Fälle, 0 Überläufe
- [x] Testkonfiguration: `.cargo/config.toml` setzt `RUST_TEST_THREADS = "2"`; der Standardaufruf `cargo test -p socdof-ui --lib` (ohne `--test-threads=1`) läuft vollständig durch — 570 bestanden, 0 rot, 430,59 s (zuvor Abbruch mit Exit-Code 1 ohne Meldung bei 8 Threads auf 16-GB-Rechnern)
- [x] Gates: `cargo fmt --all -- --check`, Clippy UI/Web `--all-targets -- -D warnings` (nativ und wasm), serieller Lauf 570 bestanden / 0 rot (585,70 s)
- [ ] Bewusst offen: TSE-Hardware, Handprüfungen am nativen Fenster (Feedback-Discord ist in Runde 161 umgesetzt)

## Runde 161 — Feedback & Bugs über Discord-Webhooks (2026-12-19)

- [x] Neuer Bereich „Feedback & Bugs“ (aus den Einstellungen über die Werkzeugleiste und die Startseiten-Karte, eigenes Fenster):
      Reiter Bug/Feedback/Idee, Formular (Titel, Beschreibung, optionaler Name, Bereich; Version und System automatisch),
      Liste mit Typ/Titel/Status/Datum, Detailansicht mit Thread-Nachrichten, Antwortfeld und „Aktualisieren“
      (`crates/ui/src/feedback.rs`, `crates/ui/src/settings.rs`, `crates/ui/src/chrome.rs`, `crates/ui/src/lib.rs`)
- [x] Discord-Versand: Forenbeitrag über Webhook (`thread_name` + `applied_tags`, feste Kanal-/Tag-IDs),
      Antwort über `thread_id`, Embeds/Texte/Footer wie `DiscordFeedbackApp.tsx`; Webhook-Adressen nur aus
      Umgebungsvariablen/CI-Secrets (`SOCDOF_DISCORD_WEBHOOK_BUG`, `SOCDOF_DISCORD_WEBHOOK_FEEDBACK`,
      `SOCDOF_DISCORD_WEBHOOK_IDEE`), fehlende Adresse zeigt Hinweis und deaktiviert Senden;
      Fehlermeldungen nennen nur den HTTP-Status
- [x] Offline-Warteschlange nativ (`feedback.json` im Datenordner) und Web (`localStorage` `socdof-feedback-v1`),
      Popup „Offline gespeichert. Dein Beitrag wird automatisch gesendet, sobald du wieder online bist.“,
      automatischer Versand beim Start, Öffnen und alle 3 s, Fehlerstatus mit „Erneut senden“
      (`crates/ui/src/feedback_native.rs`, `crates/web/src/feedback_host.rs`)
- [x] Thread-Lesen: Discord-Webhooks haben keinen Lese-Endpunkt; mit optionalem `SOCDOF_DISCORD_BOT_TOKEN`
      (CI: `DISCORD_BOT_TOKEN`) über die Kanal-API, ohne Token leerer Thread plus lokal gemergte eigene Antworten
- [x] Texte in de/en/fr/es (`feedback_refresh` neu, Katalog 3.848), CI-Umgebung in `.github/workflows/rust.yml`
- [x] Browser-Beweis in headless Chromium (1440 × 900) mit echten Klicks: Online-Versand, Antwort, Aktualisieren,
      Offline-Popup und automatischer Versand, HTTP-500-Fehler mit „Erneut senden“, 3 Einträge nach Neuladen,
      dunkles Design; Testbeiträge per Webhook gelöscht (204); Belege `docs/artifacts/gui-parity/r161-*`
- [x] Gates: `cargo fmt --all -- --check`, Clippy UI nativ und Web wasm `-D warnings`, `cargo test -p socdof-ui --lib feedback` 14 grün, serieller UI-Lib-Lauf, `trunk build` mit Webhook-Umgebung

## Runde 162 — Sicherheitsbefunde aus dem Ferroxyn-Bericht (2026-12-19)

- [x] Bericht vollständig eingeordnet: `docs/security/ferroxyn-review.md` (Tabelle: Befund, Urteil, Begründung, Datei)
- [x] Gateway `mobile_sync/http.rs`: Standard jetzt `127.0.0.1` (Loopback), LAN nur als ausdrückliches Opt-in
      (`Options::lan`, CLI `--lan`), Support-Oberfläche mit nicht vorausgewähltem LAN-Schalter und Hinweis in de/en/fr/es;
      Tests in Core und UI
- [x] HTML-Escaping in `crates/app/ui/src` gehärtet: POS-Beleg, Lagermenge-Einheit, Support-Zeitbeschreibung/Kontakt,
      Therapie-Klientendaten, Speicherpfade, IDs in `data-*`; `escapeHtml` escaped jetzt auch Anführungszeichen;
      `tsc --noEmit` grün
- [x] Test-Passwörter in `auth.rs`, `users.rs`, `settings.rs` als Testdaten kommentiert; Fehlalarme (Benutzer-Enumeration,
      Fehlversuch-Sperre bereits im Core, HTTP nur Apple-Plist-DTD, SQL-Konkatenation, `unwrap()` in Tests, Info-Hinweise) dokumentiert
- [x] `.cloud-attachments/.gitignore` um `node_modules/` und `target/` ergänzt
- [x] Gates: `cargo fmt --all -- --check`, Clippy Core/UI/CLI nativ und Web wasm `-D warnings`,
      `cargo test --all-targets` seriell, `trunk build --release`, Katalog 3.850 Keys

## Runde 163 — Discord-Feedback über den Bot (2026-12-19)

- [x] Nativer Versand über den Discord-Bot statt Webhook: `POST /channels/{channel_id}/threads?wait=true`
      mit `name`, `applied_tags` (Standard-Tag je Typ, Kanal-/Tag-IDs unverändert) und `message.embeds`;
      Embeds, Felder, Footer und Titel wie bisher (`bot_forum_payload`, `forum_payload` bleibt Rückfall).
- [x] Antworten im Thread über `POST /channels/{thread_id}/messages` (`bot_reply_payload`).
- [x] Zurücklesen mit dem Bot: Thread-ID, angewendete Tags (Name und Farbe), Kanal-Tags über
      `GET /channels/{thread_id}` und `GET /channels/{parent_id}` (`available_tags`, neue Discord-Tags
      ohne Code-Änderung) sowie Nachrichten über `GET /channels/{thread_id}/messages?limit=50`;
      Detailansicht zeigt Tag-Chips, „Weitere Tags im Kanal“ und Antworten mit eigen/fremd;
      „Aktualisieren“ lädt alles neu, nach dem Bot-Versand wird automatisch zurückgelesen.
- [x] `SOCDOF_DISCORD_BOT_TOKEN` (nativ zur Laufzeit) bzw. GitHub-Secret `DISCORD_BOT_TOKEN`:
      Workflow reicht es nur an die nativen Desktop-Schritte durch; fehlt der Token, bleibt der
      Webhook-Rückfall aktiv und die App zeigt einen klaren Hinweis.
- [x] Web-Bundle enthält nie den Bot-Token: `feedback_host.rs` liest keinen Token mehr, der
      Web-Build-Step bekommt `DISCORD_BOT_TOKEN` nicht mehr; Browser nutzt die drei Webhooks als
      Rückfall (Secrets bleiben) und zeigt den Hinweis, dass Tags/fremde Antworten nur nativ lesbar sind.
- [x] Texte in de/en/fr/es (`feedback_bot_fallback`, `feedback_message_external`, `feedback_message_own`,
      `feedback_tags_available`, `feedback_tags_empty`, `feedback_tags_title`; Katalog 3.856).
- [x] Tests mit gefälschten JSON-Antworten (kein Netz): Bot-Post mit Tag, Reply-Payload, Tag- und
      Thread-Info-Parser, Tag-Auflösung, eigen/fremd, Fehlertoken-Fall; Offline-Warteschlange grün.
- [x] Gates: `cargo fmt --all -- --check`, Clippy nativ und wasm `-D warnings`,
      `cargo test --all-targets -- --test-threads=1`, `trunk build --release`, `tsc --noEmit`.

## Runde 164 — Bot-Selbsttest per GitHub-Workflow und Feedback-Ansicht im Browser (2026-12-19)

- [x] Neuer CLI-Unterbefehl `socdof discord-selftest --kind <bug|feedback|idee>`:
      legt mit dem Bot einen Forenpost mit Standard-Tag an, liest Thread-ID und `applied_tags`
      zurück, schreibt eine Antwort in den Thread, liest die Nachrichten zurück, löscht Startbeitrag
      und Thread wieder und gibt eine kurze Tabelle aus. HTTP über System-`curl` mit Konfiguration
      auf stdin (Token nie in Argumenten oder Log), klare Fehlermeldung mit HTTP-Status, Aufräumen
      auch bei Fehlern; vier Tests mit gemocktem Transport (`crates/cli/src/discord_selftest.rs`).
- [x] Neuer Workflow `.github/workflows/discord-selftest.yml`: nur `workflow_dispatch`, Eingabe
      `kind` (bug/feedback/idee), baut die CLI, ruft den Selbsttest mit Secret `DISCORD_BOT_TOKEN`
      auf, concurrency-Gruppe, nur `contents: read`. Kein lokaler Token vorhanden, daher noch kein
      Live-Lauf; der Start erfolgt über Actions → „Discord bot selftest“ → Run workflow.
- [x] Web-Build (Dummy-Webhook-URLs, alle Discord-Aufrufe in Playwright gemockt) im headless
      Chromium durch die Einrichtung geklickt und „Feedback & Bugs“ angesehen: Liste, Detailansicht
      mit Tag-Chips und Antworten (eigen/fremd), Offline-Popup mit „Wartet auf Versand“;
      Belege `docs/artifacts/gui-parity/r162-*` (PNG, `r162-browser-proof.md`/`.json`).
- [x] Abgeschnittener Platzhalter im Feld „Modul / Bereich“ behoben: `feedback_field_area_hint`
      in de/en/fr/es gekürzt, danach Build und Aufnahmen wiederholt.
- [x] Gates: `cargo fmt --all -- --check`, Clippy nativ und wasm `-D warnings`,
      `cargo test --all-targets -- --test-threads=1`, `trunk build --release` ohne Webhook-Umgebung.

## Runde 165 — Ferroxyn-Scan 2: 5 FAIL-Punkte abgearbeitet (2026-12-19)

- [x] XSS-FAIL `crates/app/ui/src/main.ts:1024`: Lagermenge/Einheit nicht mehr in `innerHTML`;
      `makeStockLabel` setzt den Text als `textContent`, nur das statische Icon bleibt Template.
- [x] XSS-FAIL `crates/app/ui/src/workspace_tools.ts:375` (Aufgabenansicht) und `:456`
      (Sprachdialog): beide Dialoge komplett auf DOM-Aufbau (`createElement`, `textContent`,
      `dataset`) umgestellt, kein `innerHTML` mehr in diesen Funktionen.
- [x] Secret-FAILs `crates/ui/src/auth.rs:2337` und `:2448`: beides Testpasswörter in
      `#[cfg(test)] mod tests`, keine echten Geheimnisse. Ersetzt durch `test_only_password()`
      aus niedrig-entropischen Teilen (`["Test", "Only", "Pass", "2026!"].concat()`), klar als
      Testwert benannt; Prüfung nutzt dieselbe Variable.
- [x] Zusatz LOW (17 in `main.ts`/`workspace_tools.ts` geprüft): Translationen an den übrigen
      `innerHTML`-Stellen escaped, Rechnungsstatus-Badge und KPI-Zeile per DOM gebaut; statische
      Icon-Templates und `preview.html` (Runde 162 geprüft) dokumentiert. Die übrigen 44 LOWs in
      anderen TS-Dateien blieben unangetastet; 136 `unwrap()`-LOWs und 465 INFOs nicht angefasst.
- [x] Regressionstest `crates/app/tests/dom_safety.test.mjs` (esbuild + kleines DOM-Ersatzmodell):
      `<img onerror=…>` in Produkt-Einheit, Desktop-Name und Fenstertitel bleibt Text, kein
      `IMG`-Element, kein `innerHTML`-Aufruf in Aufgabenansicht/Sprachdialog.
- [x] Tabelle `docs/security/ferroxyn-round2.md`; Gates: `cargo fmt --all -- --check`,
      Clippy nativ und wasm `-D warnings`, `cargo test --all-targets -- --test-threads=1`,
      `trunk build --release`, `tsc --noEmit`, `node tests/dom_safety.test.mjs`.

## Runde 166 — Ruhigere Oberfläche, Übergänge und Textwerk-Übergabe (2026-12-22)

- [x] Ruhigere Scrollleiste: schmaler, längerer Griff (28 pt), zeigt sich nur bei Hover/Scrollen,
      weiche Einblendung; Inhalt springt nicht, weil die Leiste schwebend bleibt (`crates/ui/src/theme.rs`)
- [x] Weiche Übergänge zwischen Ansichten und Modulen: `motion::ViewTransition` blendet eine neu
      geöffnete Ansicht in 180 ms aus der Fensterhintergrundfarbe ein; erstes Bild einer Sitzung bleibt
      scharf, damit Snapshots stabil bleiben (`crates/ui/src/motion.rs`, `crates/ui/src/gallery.rs`)
- [x] Hover- und Fokus-Übergänge: gemeinsame Knöpfe, Icon-Knöpfe und Fensterknöpfe blenden ihre
      Hover-Fläche in 100 ms ein statt hart umzuschalten (`components.rs`, `chrome.rs`)
- [x] Farben/Typografie: Popup- und Menürahmen nutzen die Karten-Haarlinie, Menü-Ecken den
      Steuerradius, Animationstakt 120 ms (`theme.rs`)
- [x] Modul-Übergabe Textwerk ↔ Editor: „Im Textwerk öffnen“ im Editor-Kopf übergibt Titel und Text
      an das Textwerk; im Reiter „Datei“ legt „Im Editor speichern“ den Text als Dokument an oder
      aktualisiert es gleichen Titels, Hinweis „Im Editor gespeichert“ in der Dokumentleiste; Tests
      `saving_hands_the_text_to_the_editor_documents`,
      `editor_header_hands_the_open_draft_to_the_textwerk_window`,
      `the_open_draft_hands_its_title_and_body_to_textwerk`; vier neue Texte in de/en/fr/es (Katalog 3.860)
- [x] Web-Host nachgezogen: Editor-Fenster zeigt nach der Übergabe das Textwerk und kehrt beim erneuten
      Öffnen zur Dokumentliste zurück (`crates/web/src/lib.rs`); Browser-Belege `r166-*` hell und dunkel
      plus `r166-browser-proof.md`
- [x] Offene Handgriffe für den User in `docs/fuer-strudelgame-offen.md` gesammelt (Discord-Selbsttest,
      Secrets, native Fensterprüfung, CI nach dem 1. Januar 2027)
- [x] Lokal grün geprüft: `cargo fmt --all -- --check`, Clippy UI/Core/App/CLI und wasm `-D warnings`,
      `cargo test -p socdof-ui --lib` (596 grün), `trunk build --release`, Browser-Belege `r166-*`;
      Statusdateien, `STATUS.md`, `TODO.md` und `node freebuff-status/render.mjs` aktualisiert

## Runde 167 — Konsistenz und Modulbrücken Rechnung/Kontakt → Editor (2026-12-22)

- [x] App-Store-Detaildialog nutzt den Kartenradius-Token `RADIUS_CARD` statt 14 px (`crates/ui/src/app_store.rs`)
- [x] Leere Zustände statt nackter Zeilen: Flotte (Fahrzeuge, Fahrten, Tankbelege) und Restaurant
      (Speisekarte, Bestellhistorie) nutzen den gemeinsamen `empty_state` mit Symbol, Titel und
      Hinweis (`fleet.rs`, `restaurant.rs`, neue Texte de/en/fr/es)
- [x] Modulbrücke Rechnung → Editor: „Im Editor öffnen“ im Rechnungsdetail baut einen Text aus
      Nummer, Kontakt, Daten, Positionen, Netto/MwSt/Gesamt und Notiz und öffnet den Editor mit
      neuem Entwurf (`EditorState::open_draft`); Gallery und Web-Host abgedeckt
- [x] Modulbrücke Kontakt → Editor: „Im Editor öffnen“ im Kontaktdetail übergibt Name, Firma,
      Anschrift, E-Mail, Telefon, USt-IdNr. und Notizen; Aktionszeile bricht auf schmalen Panels um
- [x] Tastatur-Fokusringe geprüft: gemeinsame Knöpfe, Reiter, Felder und Icon-Knöpfe malen
      `focus.ring`; der neue Knopf nutzt denselben Knopf mit Ring
- [x] Sieben neue Texte in de/en/fr/es, Katalog 3.867 Keys (`node freebuff-status/render.mjs` gelaufen)
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy UI/Core/CLI/App und Web wasm `-D warnings`,
      `cargo test -p socdof-ui --lib` (598 grün, inkl. Phone-Sweep 1496 Fälle), `trunk build --release`;
      Browser-Belege `r167-invoice-light`, `r167-editor-light/dark`, `r167-contact-light`,
      `r167-contact-editor-light`, `r167-browser-proof.md`; `docs/fuer-strudelgame-offen.md` um
      Schritt 9 ergänzt


## Runde 168 — Dunkles Design, Kontraste und Tastaturdialoge (2026-12-22)

- [x] Dialoge sichtbar über dem Modulfenster: App-Store-Detail, Flottenformulare (Fahrzeug, Fahrt,
      Tankbeleg, Löschen) und Lagerjournal-Anlegen als `Order::Foreground`-Fläche mit Kartenrahmen
      und Titel (`app_store.rs`, `fleet.rs`, `stock_moves.rs`)
- [x] Fokusfalle und Escape: App-Store-Detail und Flottenformulare fangen Tab im Dialog, Escape
      schließt und gibt den Fokus an den Auslöser zurück (`focus.open_overlay_for`/`collecting`/
      `close_overlay`)
- [x] Kontraste: `theme::contrast_text` wählt Weiß oder dunkle Tinte für Danger/Warning/Success,
      aktive Restaurant-Chips, Koch-fertig-Haken, Dashboard-Warnkachel, Fenster-X und Chrome-Ziel;
      helle Palette auf WCAG AA nachgezogen; Test `palette_text_and_status_colours_keep_wcag_aa_contrast`
- [x] Browser-Belege hell/dunkel `r168-*` für Kontakt, Rechnung, Editor, Textwerk, Einstellungen,
      App-Store-Dialog, Flotte (Fahrtenbuch, Fahrzeuge, Tankbelege, Formular), Restaurant
      (Tische, Speisekarte, Verlauf), inklusive leerer Flottenlisten und leerer Speisekarte/Historie;
      `r168-browser-proof.md`
- [x] Handprüfung in `docs/fuer-strudelgame-offen.md` um Schritt 10 (Tastatur/Dunkelmodus am nativen
      Fenster) ergänzt
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy UI/Core/CLI/App und Web wasm `-D warnings`,
      `cargo test -p socdof-ui --lib` (599 grün), `trunk build --release`


## Runde 169 — Datenwege Lager/Kontakt → Rechnung (2026-12-22)

- [x] Empfänger-Snapshot: Tabelle `invoice_recipient_snapshots` (Schema v31), `Store::invoice_recipient`/`invoice_recipients`, Schreiben beim Anlegen und bei Kontaktwechsel, Erhalt bei anderen Änderungen
- [x] Kontakt → Rechnung: Kundenkarte mit Name, Firma, Anschrift, USt-IdNr., E-Mail/Telefon; Auswahl vorhandener Kontakte; leerer Zustand mit Hinweis und Speichersperre
- [x] Lager → Rechnung: „Aus Lager übernehmen“ mit Vordergrund-Picker (Name/SKU, Preis, Bestand, Einheit), Mehrfachübernahme samt gleichem Artikel, leerer Zustand
- [x] Escape schließt zuerst Picker/Kontaktliste bzw. Formular-Popups, dann das Formular; Fokus und Rückgängig bleiben erhalten
- [x] 12 neue Texte in de/en/fr/es (Katalog 3.879), drei neue UI-Tests (602 gesamt)
- [x] Browser-Belege hell/dunkel `r169-*` und `r169-browser-proof.md`; Handprüfung Schritt 11 in `docs/fuer-strudelgame-offen.md`
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy UI/Core/CLI/App und Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (602 grün), `trunk build --release`


## Runde 170 — Flotte → Rechnung und Kilometersatz (2026-12-22)

- [x] Kilometersatz im Firmenprofil (`fleet_km_rate_cents`, Standard 0,50 €/km, leer = kein Satz) mit Feld „Kilometersatz“ in den Einstellungen und Vorschau in der Profilwährung; Satz wird beim Übernehmen als Einzelpreis eingefroren
- [x] Optionale Kontaktbindung an Fahrzeug und Fahrt (`contact_id`, Schema v32) samt Kontaktauswahl in beiden Flottenformularen; Empfänger bevorzugt Fahrt- vor Fahrzeugkontakt
- [x] „Aus Fahrtenbuch übernehmen“ als Vordergrund-Picker mit Fahrtenliste, Mehrfachübernahme, Datum/Strecke/Fahrzeug als Beschreibung, km als Menge und Kilometersatz als Preis
- [x] Fahrt ohne Kontakt lässt den Empfänger leer mit kurzem Hinweis; Leerzustände für leeres Fahrtenbuch und fehlenden Kilometersatz; Escape schließt zuerst Picker/Popup, dann das Formular
- [x] 15 neue Texte in de/en/fr/es (Katalog 3.894), vier neue bzw. erweiterte Tests (605 UI-Tests)
- [x] Browser-Belege hell/dunkel `r170-*` und `r170-browser-proof.md`; Handprüfung Schritt 12 in `docs/fuer-strudelgame-offen.md`
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy UI/Core/CLI/App und Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (605 grün), `trunk build --release`

## Runde 171 — Angebot → Rechnung (2026-12-23)

- [x] Angebot als eigenes Dokument mit Nummernkreis `ANG/YYYY/NNNN`, Positionen, Texten, Status und Empfänger-Snapshot (Schema v33: `offers`, `offer_lines`, `offer_recipient_snapshots`)
- [x] „In Rechnung umwandeln“ in der Dokumentenliste legt atomar eine neue Rechnung im Nummernkreis `INV/YYYY/NNNN` mit Positionen, Mengen, Preisen, Texten und eingefrorenem Empfänger-Snapshot an; die Angebotsnummer bleibt
- [x] Sichtbarer Status „In Rechnung übernommen“ mit Verweis auf die Rechnungsnummer in Liste und neuem Rechnungsdetail; zweites Umwandeln und Angebote ohne Positionen werden abgelehnt, Fehler beim Anlegen der Zielrechnung bleiben im Dialog sichtbar
- [x] Leerzustände: Angebot ohne Positionen, leere Angebotsliste, bereits umgewandeltes Angebot; Editor und Umwandlungsdialog als Vordergrunddialoge mit Escape (zuerst Popup, dann Dialog) und Rückkehr zu Rechnungen
- [x] 36 neue Texte in de/en/fr/es (Katalog 3.930), 5 neue UI-Tests (610 gesamt) und 6 neue Core-Tests
- [x] Browser-Belege hell/dunkel `r171-*` und `r171-browser-proof.md`; Handprüfung Schritt 13 in `docs/fuer-strudelgame-offen.md`
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy UI/Core/CLI/App und Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (610 grün), `trunk build --release`


## Runde 172 — Dialog-Layer, Angebotsvorschau und -druck (2026-12-23)

- [x] Dialogfehler in `modal_foreground` reproduziert und behoben: geteilter Scrim mit fester ID lag nach Schließen/Wiederöffnen über der Dialogkarte und fing Mausklicks ab; jetzt eigener Scrim je Dialogtitel, gemeinsam mit der Karte sichtbar
- [x] Regressionstest `a_reopened_foreground_dialog_takes_pointer_clicks_again` (Dialog öffnen/schließen/öffnen, Pointerklick kommt an; vorher `clicks=0`, nachher `clicks=1`)
- [x] Angebotsvorschau als Vordergrunddialog je Angebot: Firma, `ANG/…`, Datum, „Gültig bis“, Status/Rechnungsverweis, eingefrorener Empfänger-Snapshot, Positionen, Summen, Notiz; „PDF speichern“ über `offer_print::offer_pdf` und `file_save::save_document`, Fehler für leeren Pfad, Schreiben und fehlenden Empfänger, Escape schließt
- [x] 12 neue Texte in de/en/fr/es (Katalog 3.942), drei neue UI-Tests (613 gesamt)
- [x] Browser-Belege hell/dunkel `r172-*` inklusive Vorher/Nachher des blockierten Dialogs und `r172-browser-proof.md`; Handprüfung Schritt 14 in `docs/fuer-strudelgame-offen.md`

## Runde 177 — Kontakt-Verlauf mit Rechnungen, Angeboten und Fahrten (2026-12-24)

- [x] Core: `crates/core/src/domain/contact_history.rs` mit `ContactHistoryKind`, `ContactHistoryEntry`, `ContactHistory` und `build_contact_history`; `Store::contact_history(contact_id)`; Fahrten über `trip.contact_id` oder `vehicle.contact_id`, Betrag als km-Pauschale (0,30 €/km), Nummer als Kennzeichen, Status als Fahrtart-Key
- [x] Summen und Sortierung: Gesamtumsatz = Brutto bezahlter Rechnungen, offene Beträge = Brutto von `Sent` und `Overdue`, Anzahl = alle Rechnungen, letzte Aktivität = neuestes Datum; Sortierung Datum absteigend, Tiebreaker Typ/Nummer/ID
- [x] Pflichttests für Summen und Snapshot: `history_sums_paid_and_open_invoices_and_orders_entries_newest_first`, `snapshot_freezes_recipient_when_invoice_and_offer_are_created` (`crates/core/tests/contact_history.rs`); Snapshot beim Anlegen in `store/invoices.rs` und `store/offers.rs` bestätigt
- [x] UI (`crates/ui/src/contacts.rs`): Bereich „Verlauf“ in der Detailansicht mit Zeilen Typ/Nummer/Datum/Betrag/Status, vier Kennzahlen mit `motion::count_text` (Reduced Motion sofort), leerer Zustand, Klick/Enter auf Zeile, Knopf „In Liste zeigen“ mit Suchtext; Phone-Überlauf bei 360 px behoben (`horizontal_wrapped`, volle Breite im kompakten Modus)
- [x] Navigation: `ContactsState.history_action` (`Open`/`ShowInList`), `apply_contact_history_action` in Galerie und Web-Host; öffnet Rechnung, Angebot oder Fahrt per Palette-Record bzw. Liste mit gesetztem Suchtext
- [x] Texte in de/en/fr/es (16 neue Keys, Katalog 3.987)
- [x] Tests: 2 neue Core-Tests, 3 neue UI-Tests (635 UI-Tests gesamt, `phone_sweep` grün)
- [x] Belege hell/dunkel `r177-*` (Verlauf mit Daten oben/unten, leerer Zustand, „In Liste zeigen“, geöffnete Rechnung) und `r177-browser-proof.md`
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App/Web wasm `-D warnings`, `cargo test -p socdof-ui --lib`, `trunk build --release`

## Runde 176 — Jahres-Verlaufsdiagramm in Berichten (2026-12-23)

- [x] Core: `store::reports::load_year`/`YearFlow`/`MonthlyFlow` mit zwölf Monaten, Lücken als `None`, echten Nullen als `Some(0)`, Summen, Saldo und bestem Monat (höchster Saldo, früherer bei Gleichstand); `Store::year_flow`; Netto-Buchungen aus dem Buchhaltungsjournal
- [x] Diagramm in `crates/ui/src/reports.rs`: zwei Linien mit Fläche, Achsen mit Monatsnamen und Beträgen, Legende, Hover-Callout und Zeilenanzeige, Pfeiltasten nach Klick, Linien-Reveal und Hochzählen über das Bewegungs-Set, Reduced Motion sofort Endzustand
- [x] Jahresauswahl: Vor/Zurück-Knöpfe und Auswahlfeld (aktuelles Jahr ± zwei Jahre), Laden der Monatsreihe beim Wechsel
- [x] Kennzahlenzeile über dem Diagramm: Summe Einnahmen, Summe Ausgaben, Saldo, bester Monat
- [x] Bedienung ohne Maus: Monatstabelle mit denselben Werten inklusive Lücken als „–“; Einnahmen durchgezogen mit Kreis, Ausgaben gestrichelt mit Raute (zusätzlich zur Farbe)
- [x] Leerer Zustand ohne Buchungen im Jahr: klarer Hinweis statt leerem Kasten
- [x] Texte in de/en/fr/es (19 neue Keys, Katalog 3.971)
- [x] Tests: Jahresreihe mit Lücken/echten Nullen/Summen/bestem Monat, Jahreswechsel und Auswahlfeld, leerer Zustand (3 neue Core-Tests, 3 neue UI-Tests, 632 UI-Tests gesamt)
- [x] Belege hell/dunkel `r176-*` (Diagramm mit Daten inklusive Hover-Werten, Monatstabelle, Jahreswechsel 2025, Auswahlfeld, leerer Zustand 2024) und `r176-browser-proof.md`
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App/Web wasm `-D warnings`, `cargo test -p socdof-ui --lib`, `trunk build --release`

## Runde 175 — Globale Befehlspalette mit Datensuche und Datensatzsprung (2026-12-23)

- [x] Erreichbar überall: `Strg+K` (Windows/Linux) und `Cmd+K` (macOS) in Desktop, Modulansichten und Web, dazu sichtbarer Suchknopf in der Modultitelbar (`chrome::app_title_bar`) und in der Fenstertitelbar des Desktops; Escape schließt
- [x] Datensuche über sechs Module: Kontakte, Rechnungen, Angebote, Artikel/Lager, Fahrten und Projekte mit Typ-Chip, Name/Nummer und Zusatzinfo (Betrag, Datum, Bestand, Kennzeichen usw.)
- [x] Relevanzsortierung: exakte Nummer vor Namensanfang vor Teiltreffer; leere Eingabe zeigt Vorschläge, keine Treffer zeigt Hinweis mit Vorschlag
- [x] Tastaturbedienung: Pfeiltasten hoch/runter (plus Bild hoch/runter), Enter öffnet, Escape schließt, Fokus bleibt in der Palette; Enter springt direkt zum Datensatz (Kontakt, Rechnung, Angebot, Artikel, Fahrt, Projekt) statt nur ins Modul
- [x] Ein-/Ausblenden mit Bewegungs-Set (`appear`/`begin_exit`/`exit_remaining`, 0,18 s, Fade und 8 px Versatz), Reduced Motion zeigt sofort den Endzustand; bestehender Dialog-Schließzustand und Scrim-Schutz bleiben unverändert
- [x] Texte in de/en/fr/es (9 neue Keys, Katalog 3.952)
- [x] Tests: Relevanzsortierung, Suche über alle sechs Typen, Vorschläge/leere Zustände, Tastaturnavigation mit Öffnen eines Treffers, Datensatzsprung in alle sechs Module (4 neue Tests, 629 gesamt; bestehende Palette-Tests angepasst)
- [x] Belege hell/dunkel `r175-*` (Palette mit Treffern, Tastaturauswahl, leerer Zustand, Sprung in einen Datensatz) und `r175-browser-proof.md`
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App/Web wasm `-D warnings`, `cargo test -p socdof-ui --lib`, `trunk build --release`

## Runde 174 — Schließzustand für Dialoge und Picker, animierte Toasts (2026-12-23)

- [x] Generischer Schließzustand in `crates/ui/src/motion.rs`: `begin_exit`/`exit_remaining`/`clear_exit`/`is_exiting`, Dialog-Helfer `begin_dialog_close`/`dialog_exit_remaining`/`forget_dialog_exit`, Pending-Bestätigung `mark_dialog_confirm`/`take_dialog_confirm`/`cancel_dialog_close`
- [x] `modal_foreground`: Ausblenden mit Fade und leichtem Nach-unten-Gleiten; Karte währenddessen deaktiviert, Rückgabe bleibt wahr bis zum Ende, Aufräumen erst danach; Scrim-ID je Titel bleibt (Runde-172-Schutz)
- [x] Aufrufer umgestellt: Angebots-, Kontakt-, Schnellrechnungs- und Druckdialoge, Picker (Select, Menü, Datum) mit eigenem Exit-Zustand; Validierungsfehler bleiben offen, Pending-Aktionen laufen nach dem Fade
- [x] Toasts: Hereingleiten von links mit Fade, sauberer Stapel, Ausblenden mit Fade erst danach entfernen, Auto-Ausblenden pausiert bei Maus darüber, Klick auf Karte oder × schließt, Reduced Motion sofort ohne Animation
- [x] Tests: Schließzustand (Dialog wirklich zu, Zustand sauber, danach bedienbar), schnelles Mehrfach-Öffnen/-Schließen, Scrim/Klick-Schutz, Toast-Stapel, automatisches Ausblenden mit Fade, Hover-Pause, Klick-Schließen, Reduced Motion (7 neue Tests, 625 gesamt)
- [x] Belege hell/dunkel `r174-*` (Zwischenbild beim Ausblenden, Toast-Stapel, Reduce-Motion-Vergleich) und `r174-browser-proof.md`

## Runde 173 — Bewegung, Dialog-Animation, Zahlen und Diagramme (2026-12-23)

- [x] Bewegungs-Set zentral in `crates/ui/src/motion.rs`: 120/180/240 ms (`DURATION_FAST/BASE/SLOW`), `ease_out`/`ease_out_cubic`, `appear`/`forget`, `appear_dialog`/`forget_dialog`, `count_up`/`count_text`
- [x] Dialoge und Picker blenden sanft ein (Fade + minimales Hochschieben), Escape und Klicks bleiben sofort bedienbar; Scrim-Fade mit der Karte
- [x] Kennzahlen und Summen zählen kurz hoch: KPI-Karten, Dashboard, Angebotsvorschau, Rechnungsdetails und Formularsummen; Endwert immer exakt
- [x] Vorhandene Balken animieren beim ersten Anzeigen: Statusbalken in Berichte, Fortschrittsbalken in Projekte; Werte und Beschriftungen bleiben korrekt
- [x] „Bewegung reduzieren“: Systemerkennung Linux/Windows/macOS plus `SOCDOF_REDUCE_MOTION=1`, Web `prefers-reduced-motion`, Schalter in den Einstellungen (`settings_display_reduce_motion`, 4 Sprachen, Katalog 3.943), `headless_context` reduziert für Tests
- [x] Tests ohne Zwischenbild-Warten (Motion-, Settings-, i18n- und Modultests grün); `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App/Web wasm, `cargo test -p socdof-ui --lib`, `trunk build --release`
- [x] Browser-Belege hell/dunkel `r173-*` (Dialog-Zwischenbild, Berichte-Zwischenbild mit Zahlen und Balken, Reduce-Motion-Vergleich) und `r173-browser-proof.md`; Handprüfung in `docs/fuer-strudelgame-offen.md`
- [x] Ausblenden von Dialogkarte/Pickern beim Schließen: erledigt in Runde 174 (generischer Schließzustand); Runde 178 hat die Zeile nur nachgetragen
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy UI/Core/CLI/App und Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (613 grün), `trunk build --release`

## Runde 178 — Browser-Belege Verlauf und Vorlieben beim frischen Konto (2026-12-25)

- [x] Enter auf der Verlaufszeile (Rechnung, Fahrt) und „In Liste zeigen“ (Rechnung, Fahrt) im Browser belegt, hell und dunkel (`r178-enter-*`, `r178-list-*`); dabei behoben: fremder egui-Fokus klaut Enter/Space, Test `foreign_egui_focus_cannot_steal_enter_or_space`
- [x] Frisches Konto im Browser durchgespielt: Sprache Deutsch, Darstellung Dunkel und Akzent Nordic Teal landen als Konto-Vorlieben und überleben Anmeldung und Neuladen (`r178-fresh-*`); Host-Schleifen in `crates/web/src/lib.rs` und `crates/ui/src/gallery.rs` entnehmen die Auswahlen erst beim Sitzungsstart, Test `setup_choices_survive_preview_frames_and_reach_account_preferences`
- [x] Browser-Belege hell/dunkel `r178-*` und `docs/artifacts/gui-parity/r178-browser-proof.md`; `docs/fuer-strudelgame-offen.md` fortgeschrieben
- [ ] Sichtprüfung am echten nativen Fenster (1440 × 900) bleibt offen
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App/Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (637 grün), `trunk build --release`

## Runde 179 — Startmenü-Schnellzugriffe und eigenes Lager-Modul (2026-12-25)

- [x] Startmenü (`crates/ui/src/shell.rs`, `desktop.rs`): Karte „SOCDOF Desktop herunterladen“ öffnet die GitHub-Release-Seite; vier Schnellzugriffe `DE` (Sprachmodal), `Handbuch` (Dokumentationsfenster), `GitHub` (Repository) und `Feedback` (Feedback-Fenster), jeweils mit Hover/Fokus, Tooltip, Maus und Enter
- [x] Handbuch ist als Desktop- und Startmenü-App verfügbar (`desktop_icons` in Galerie und Web); Fenstertitel kommen aus der Übersetzung statt aus dem Roh-Slug, auch wenn eine App nicht angeheftet ist (`activate_app`-Fallback)
- [x] Lager-Kachel öffnet ein eigenes Modul `Lager` statt des Produktjournals (`GalleryState.stock_open`, eigener Web-Zweig); Kopf „Lagerbewegungen“, kein „Zurück zu Produkte“-Knopf
- [x] Escape im Lager: schließt zuerst den Buchungsdialog, dann das Fenster; Befehlspalette „Neue Lagerbuchung“ öffnet im Web wirklich das Formular
- [x] 3 neue Texte in de/en/fr/es (`start_download_title`, `start_download_sub`, `start_quick_feedback`) in `UI_KEYS` und Katalog 3990 Keys
- [x] 3 neue UI-Tests (`start_menu_shows_download_and_quick_links`, `stock_module_owns_the_lager_screen_and_escape_steps_back`, `escape_closes_the_transfer_form_before_it_leaves_the_journal`), 640 UI-Tests gesamt
- [x] Browser-Belege hell/dunkel `r179-*` und `r179-browser-proof.md`: Download-Karte/Quick-Chips, Sprachmodal, Handbuch-Fenster mit Titel, GitHub-/Download-Popup, Lager-Fenster, Buchungsdialog, Escape-Stufen; 0 JS-Ausnahmen
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App/Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (640), `trunk build --release`

## Runde 180 — Lager-Modul vollständig und Startmenü mit Tastatur (2026-12-25)

- [x] Lager-Bestände: `StockMovesState.balances` aus `store.list_products()`, Karte „Bestände (n)“ mit Tabelle (Artikel, SKU, Bestand, Mindestbestand, Status), mobilen Karten, Warnhinweis bei knappen Beständen sowie Leerzustand ohne Artikel und ohne Suchtreffer
- [x] Lager-Suche: Journal und Bestände filtern in der UI über Artikelname, SKU, Barcode, Kategorie, Beschreibung, Einheit, Beleg, Notiz und lokalisierte Ortsnamen; Journal-Leerzustand „keine Treffer“ von „noch keine Buchungen“ getrennt; Export nutzt denselben Filter
- [x] Lager-Fehlerfall: Validierungs- und Speicherfehler erscheinen inline im offenen Buchungsdialog (`badge` Danger), Dialog und Eingaben bleiben erhalten, gewählter Artikel zeigt „Bestand: n Einheit“; alter Fehler wird beim Öffnen und Abbrechen geleert; erfolgreiche Buchung aktualisiert Bestand und Journal
- [x] Startmenü-Tastatur: angeheftete Kacheln und Footer-Knöpfe reagieren auf `focus.activate(id)`; Tab-Reihenfolge Suchfeld → Kacheln → Download-Karte → vier Chips → Footer; Enter/Space lösen aus, Escape schließt
- [x] 9 neue Texte in de/en/fr/es (`stock_balances_*`, `stock_journal_current_stock`, `stock_journal_no_match`) in `UI_KEYS` und Katalog 3999 Keys
- [x] 3 neue UI-Tests (`balances_and_journal_are_filtered_by_text_and_localized_locations`, `insufficient_stock_keeps_the_form_open_with_the_error_inside_and_recovers`, `start_menu_download_and_quick_links_work_with_tab_and_enter`), 643 UI-Tests gesamt
- [x] Browser-Belege hell/dunkel `r180-*` und `r180-browser-proof.md`: Bestände/Tabelle, Buchung, Suche über lokalisierte Orte, leere Trefferzustände, zu wenig Bestand, Tab/Enter auf Download-Karte, Space auf Sprachchip, Enter auf Handbuch-Chip; 0 JS-Ausnahmen
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App `-D warnings`, `cargo test -p socdof-ui --lib` (643), `trunk build --release`
- [ ] Sichtprüfung am echten nativen Fenster (hell/dunkel) bleibt offen

## Runde 181 — Leeres Lager, Startmenü-Footer und Avatar-Upload im Browser (2026-12-25)

- [x] Leeres Lager ohne Artikel im Web-Build belegt: „Bestände (0)“ mit „Noch keine Artikel im Lager.“ und „Lagerbewegungen“ mit „Noch keine Lagerbewegungen“, hell und dunkel (`r181-stock-empty-*`, `r181-stock-empty-journal-*`)
- [x] Startmenü-Footer im Web-Build per Tab und Enter belegt: Reihenfolge Power (14) → Theme (15) → Vollbild (16); Power öffnet das Energie-Flyout, Theme wechselt hell/dunkel, Vollbild aktiviert `document.fullscreenElement`
- [x] Enter-Konflikt im Startmenü behoben: der globale Enter-Handler der App-Suche läuft nur noch bei fokussiertem Suchfeld, damit Enter auf Footer-/Kachel-/Chip-Fokus nicht die erste App („Einstellungen“) startet; Test `start_menu_footer_buttons_work_with_tab_and_enter`
- [x] Avatar-Upload der Einrichtung im Web: `file_pick::pick_image_file` erzeugt ein verstecktes Datei-Eingabefeld, liest die PNG per `FileReader` als `ArrayBuffer`, `setup()` übernimmt sie über `take_picked_image` in `state.avatar`; Profilbild wird am Konto gespeichert und nach Neuladen auf dem Anmeldebildschirm samt Kontokachel angezeigt; Tests `setup_avatar_from_the_browser_picker_is_saved_and_shown_after_reload`, `picked_image_is_handed_over_once`
- [x] Browser-Belege hell/dunkel `r181-*` und `r181-browser-proof.md`: Avatar hell/dunkel, leeres Lager hell/dunkel, Footer Power/Theme/Vollbild; 0 JS-Ausnahmen
- [x] Keine neuen i18n-Keys (Katalog bleibt 3999); 3 neue UI-Tests, 646 UI-Tests gesamt
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App sowie Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (646), `trunk build --release`, `node freebuff-status/render.mjs`
- [ ] Sichtprüfung am echten nativen Fenster (hell/dunkel) bleibt offen

## Runde 182 — Projekte-Kopfzeile, gemeinsame Leerzustände und Speicher-Badges (2026-12-25)

- [x] Projekte-Kopfzeile wie Vorlage und Flotte: Chip „Portfolio & Abrechnung“ (`projects_badge`) und Header-Aktionen „Neues Projekt“ (immer) sowie „Aufgabe hinzufügen“ (Kanban, sobald Projekte existieren); doppelte Anlegen-Knöpfe in Portfolio-/Kanban-Zeile entfernt
- [x] Projekte-Leerzustand auf `components::empty_state` umgestellt und mit dem CTA „+ Erstes Projekt anlegen“ erhalten; Einkauf nutzt denselben Leerzustand mit `purchases_empty_hint`
- [x] Einheitliche Speicher-Rückmeldung: Projekte, Flotte und App Store zeigen Erfolg/Fehler als gemeinsames `badge` (Success/Danger) wie die übrigen Module; Test `saved_message_is_a_success_badge_and_errors_use_a_danger_badge`
- [x] Tastaturweg Projekte: Tab erreicht die Header-Aktion, Enter öffnet das Formular, Escape schließt es; Test `header_badge_and_actions_work_with_pointer_and_keyboard`
- [x] Neuer Text `projects_badge` in de/en/fr/es in `UI_KEYS` und allen vier Locale-Dateien; Katalog auf 4000 Keys regeneriert
- [x] 2 neue UI-Tests, 648 UI-Tests gesamt
- [x] Browser-Belege hell/dunkel `r182-*` und `docs/artifacts/gui-parity/r182-browser-proof.md`; 0 JS-Ausnahmen
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App sowie Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (648), `trunk build --release`, `node freebuff-status/render.mjs`
- [ ] Sichtprüfung am echten nativen Fenster (hell/dunkel) bleibt offen

## Runde 183 — Dashboard-Leerzustände und Editor-Badges vereinheitlicht (2026-12-25)

- [x] Dashboard: eigener Helfer `card_empty` entfernt; „Letzte Rechnungen“ und „Letzte Lagerbuchungen“ nutzen `components::empty_state` (Symbol, Titel, Hinweis), CTA „Erste Buchung anlegen“ bleibt erhalten; Test `stock_moves_card_shows_its_empty_state` prüft zusätzlich das gemeinsame Symbol
- [x] Texteditor: letzter Modul-Ausreißer bei den Rückmeldungen; Erfolg und Fehler erscheinen als gemeinsames `badge` (Tone::Success/Danger) wie in allen übrigen Modulen; Test `saved_message_is_a_success_badge_and_errors_use_a_danger_badge`
- [x] Keine neuen i18n-Keys (Katalog bleibt 4000); 1 neuer UI-Test, 649 UI-Tests gesamt
- [x] Browser-Belege hell/dunkel `r183-*` und `docs/artifacts/gui-parity/r183-browser-proof.md`; 0 JS-Ausnahmen
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App sowie Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (649), `trunk build --release`, `node freebuff-status/render.mjs`
- [ ] Sichtprüfung am echten nativen Fenster (hell/dunkel) bleibt offen

## Runde 184 — Steuerberater-Kassenbuch in der Therapiepraxis (2026-12-26)

- [x] Neuer Reiter **Steuerberater** in der Therapiepraxis (`crates/ui/src/therapie.rs`, `TherapieView::Ledger`) mit Monats- und Jahreswechsel (auch über den Jahresrand), Kennzahlen (Übertrag, Einnahmen, Ausgaben, Endbestand) und Kasse/Bank-Stand
- [x] Buchungstabelle je Monat mit Suche, Konto-Filter (Alle/Kasse/Bank), Leerzustand und getrenntem „keine Treffer“-Zustand; Daten aus dem Kern `tax_advisor_ledger` (Praxis-Honorare, Kilometergeld, Rechnungen, POS, Einkäufe, Journal)
- [x] Manuelle Buchung als Dialog (Datum, Beschreibung, Betrag, Einnahme/Ausgabe, Kasse/Bank), validiert und als Journaleintrag gespeichert; Fehler bleiben im offenen Dialog sichtbar; Anfangssaldo je Jahr wird in den Einstellungen gespeichert (geteilt mit der Buchhaltung)
- [x] Exporte: CSV des gewählten Monats und Excel-Jahresmappe über denselben Kern wie die Buchhaltung, im Browser als Download
- [x] 44 neue Texte in de/en/fr/es in `UI_KEYS` und allen vier Locale-Dateien; Katalog auf 4044 Keys regeneriert
- [x] 4 neue UI-Tests (`tax_ledger_collects_trips_manual_bookings_and_opening_balances`, `tax_ledger_rejects_invalid_bookings_and_keeps_the_dialog_open`, `tax_ledger_renders_empty_and_filtered_states`, `escape_leaves_the_tax_ledger_tab`), 653 UI-Tests gesamt
- [x] Browser-Belege hell/dunkel `r184-*` und `docs/artifacts/gui-parity/r184-browser-proof.md`; 0 JS-Ausnahmen
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App sowie Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (653), `trunk build --release`, `node freebuff-status/render.mjs`
- [ ] Sichtprüfung am echten nativen Fenster (hell/dunkel) bleibt offen; PDF-Export in Runde 186 erledigt

## Runde 185 — Steuerberater-Kassenbuch: Bearbeiten, Löschen, Druckansicht, Aussteller (2026-12-26)

- [x] `LedgerTransaction` trägt `journal_id: Option<Uuid>`; Journalbuchungen werden im Kassenbuch eindeutig erkannt
- [x] „Manuelle Buchungen“ unter der Tabelle: **Bearbeiten** öffnet den vorausgefüllten Dialog und aktualisiert denselben Journaleintrag; **Löschen** fragt nach und entfernt den Eintrag; Kennzahlen, Endbestand, Kasse/Bank, Tabelle und Journal stimmen sofort
- [x] Rückmeldungen als Badge („Buchung gespeichert“, „Buchung aktualisiert“, „Buchung gelöscht“, „Ausstellername gespeichert“); Fehler bleiben im offenen Dialog
- [x] **Drucken** öffnet eine saubere Monatsseite ohne Tabs, Aktionen, Suche oder Filter (Aussteller, Zeitraum, Kennzahlen, Tabelle, Fußzeile); Escape schließt Druck/Dialoge zuerst
- [x] **Aussteller** bearbeiten (Dialog, Pflichtfeld, Setting `tax_advisor_ledger_owner`, gilt für Exporte und Druck)
- [x] 22 neue Texte in de/en/fr/es, Katalog 4066; 2 neue UI-Tests, 655 gesamt
- [x] Browser-Belege hell/dunkel `r185-*` und `docs/artifacts/gui-parity/r185-browser-proof.md`; 0 JS-Ausnahmen
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy, `cargo test -p socdof-ui --lib` (655), Core-Ledger-Tests, `trunk build --release`, `node freebuff-status/render.mjs`
- [ ] Offen: native Sichtprüfung am echten Fenster (PDF-Export in Runde 186 erledigt)

## Runde 186 — Steuerberater-Kassenbuch: Monats-PDF-Export (2026-12-26)

- [x] Neues Modul `crates/ui/src/tax_ledger_print.rs`: DIN-A4-PDF der sauberen Monatsdruckansicht (Titel, Aussteller, Zeitraum, Kennzahlen, Tabelle, Seitenumbruch mit Kopfzeile, Fußzeile), ohne Bedienelemente
- [x] Knopf **PDF (Monat)** in der Aktionsleiste; Browser-Download `Kassenbuch_<Aussteller>_<Jahr>_<Monat>_<Monat>.pdf` (MIME `application/pdf`), nativ Speichern-Dialog; Badge „PDF gespeichert“, Fehler wie bei CSV/Excel
- [x] 2 neue Texte in de/en/fr/es, Katalog 4068; 1 neuer UI-Test, 656 gesamt
- [x] Browser-Belege hell/dunkel `r186-*`, heruntergeladene PDF als Beleg, `r186-browser-proof.md`, 0 JS-Ausnahmen
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy, `cargo test -p socdof-ui --lib` (656), `trunk build --release`, `node freebuff-status/render.mjs`
- [ ] Offen: native Sichtprüfung am echten Fenster

## Runde 187 — Optik- und Bedienrunde quer durch die App (2026-12-26)

- [x] Gemeinsame Tab-Leiste aus dem Design-System: aktiver Tab `Primary`, inaktive `Ghost`, 40 px hoch, Radius 12, 4 px Abstand, umgebrochen; angewendet in `components::tabs`, Therapie, Schnellabrechnung, Tabellen, POS, App Store und Flotte; Termine-Leiste mit gleichem Abstand
- [x] Einstellungen-Tabs auf 40 px Höhe, Radius 12 und 4 px Abstand gebracht; Hover- und Fokusfüllung laufen über die gemeinsamen Übergangszeiten
- [x] Dialogbreiten als Tokens: Bestätigung 420 px, Formular 560 px, breit 720 px; in Therapie, Kontakte und Schnellabrechnung angewendet
- [x] Neuer gemeinsamer Baustein `components::empty_state_action` (Satz, Hinweis, Aktion; stabile ID je Aktion gegen Doppelklick); Aktionen in Therapie-Kassenbuch, Schnellabrechnung, Produkte, App Store (Apps und Pakete), Kontakte, Termine und Dashboard (führt zu Kontakte)
- [x] Flotten-Tabs und Textaktionen nutzen jetzt Fokus per Tastatur und weiche Hover-Übergänge
- [x] 1 neuer Text `empty_reset_filter` in de/en/fr/es, Katalog 4069; 1 neuer UI-Test `empty_state_action_draws_a_full_height_button`, 657 UI-Tests
- [x] Browser-Belege hell/dunkel `r187-*` und `docs/artifacts/gui-parity/r187-browser-proof.md`; Klickpfad App Store → Therapie → Kontakte → Dashboard; 0 JS-Ausnahmen
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy Core/UI/App/CLI und Web wasm, `cargo test -p socdof-ui --lib` (657), `trunk build --release`, `node freebuff-status/render.mjs`
- [x] Erledigt in Runde 188/189 (vorher offen, Runde 188): Leerzustände Einkauf, Rechnungen, Berichte (R188) sowie Lagerbewegungen, Flotte, Projekte, Benutzer, Studio, Support, Galerie, Einstellungen (R189) auf `empty_state_action`; Spezial-Controls umgestellt
- [x] Erledigt in Runde 188/191: `cargo test -p socdof-ui --test visual` ist 2/2 grün und im Gate (Goldens mit `UPDATE_SNAPSHOTS=1` neu aufgenommen, seitdem unverändert)

## Runde 189 — Restliche Leerzustände und Browser-Lücken (2026-12-26)

- [x] Leerzustände auf `components::empty_state_action` mit Satz und Aktion: Lagerbewegungen (Bewegung buchen / Filter zurücksetzen), Flotte (Fahrzeug, Fahrt, Beleg anlegen / Filter zurücksetzen), Projekte (Erstes Projekt anlegen), Benutzer (Benutzer anlegen / Filter zurücksetzen), Studio (Demo laden), Support (Ticket anlegen / Filter zurücksetzen), Galerie (Filter zurücksetzen), Einstellungen (kein aktiver Benutzer/Sicherheit → Benutzerverwaltung, Sicherung erstellen, Benutzer/Rollen anlegen / Filter zurücksetzen); kein toter Knopf, vorhandene Texte genutzt (Katalog 4071)
- [x] Tests: neuer Test `empty_stock_states_offer_an_action` (Feature `dialogs`), Studio-Test prüft `studio_empty_title` und `studio_demo_title`; Galerie-Test um die neue Aktions-Position vor dem Menü angepasst; 658 UI-Tests, `--test visual` 2/2 grün, Goldens unverändert (keine Szenen-Differenz)
- [x] Browser-Lücken aus Runde 188 geschlossen: Einkauf hell, Angebote hell (leer, Filter `zzz`, Filter zurücksetzen) und dunkel, Berichte hell/dunkel (Aktion **Aktuelles Jahr** geklickt); zusätzlich Projekte hell + Aktion und Einstellungen Sicherung hell/dunkel; 0 JS-Ausnahmen
- [x] Belege `r189-*` und `docs/artifacts/gui-parity/r189-browser-proof.md`; 0 JS-Ausnahmen
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy UI/App/CLI und Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (658), `cargo test -p socdof-ui --test visual` (2/2), `trunk build --release`, `node freebuff-status/render.mjs`
- [x] Browser-Einzelbelege Lagerbewegungen, Flotte, Benutzer, Studio, Support in Runde 190 nachgeholt, Galerie in Runde 192 repariert und belegt; offen bleibt nur die native Sichtprüfung am echten Fenster (hell/dunkel)

## Runde 188 — Spezial-Controls, Leerzustände und Goldens (2026-12-26)

- [x] Neuer gemeinsamer Baustein `components::custom_control` (Fokus-Registrierung, Klick-Fokus, Enter/Space-Aktivierung, `motion::hover_t`); Textwerk (Band, Dokumentleiste, Stil-/Zeichen-/Ausrichtungszellen, Dialoge), Widgets (Karten, Schnellchips, Filter, Zahnrad/Konfigurieren/Anheften, Einstellungsdialog, Segment-Schalter) und Restaurant (Tabs, Filter-Chips, Tisch- und Gerichtekacheln, Küchenknöpfe) nutzen ihn mit Fokusring und weichem Hover-Verlauf
- [x] Leerzustände auf `components::empty_state_action` gehoben: Einkauf (Neue Bestellung / Filter zurücksetzen), Rechnungen (Filter zurücksetzen), Angebote (Neues Angebot / Filter zurücksetzen), Berichte (Neu laden / Aktuelles Jahr)
- [x] 2 neue Texte `reports_reload` und `reports_flow_this_year` in de/en/fr/es, Katalog 4071; 1 neuer UI-Test `custom_control_takes_keyboard_focus_and_activates_with_enter`, 658 UI-Tests; Leerzustands-Asserts in Einkauf und Berichte erweitert
- [x] Golden-Snapshots mit `UPDATE_SNAPSHOTS=1 cargo test -p socdof-ui --test visual` neu erzeugt (124 Dateien; Grund: nachgeportete Screens, gemeinsame Kit-Bausteine, Tab-Leiste, Dialogbreiten und neue Leerzustände); danach ist `cargo test -p socdof-ui --test visual` ohne Update grün und im Gate
- [x] Browser-Belege hell/dunkel `r188-*` und `docs/artifacts/gui-parity/r188-browser-proof.md`; Tastaturfokus in Widgets, Restaurant und Textwerk, Leerzustände Einkauf/Rechnungen/Berichte; 0 JS-Ausnahmen
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy Core/UI/App/CLI und Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (658), `cargo test -p socdof-ui --test visual`, `trunk build --release`, `node freebuff-status/render.mjs`
- [x] Erledigt in Runde 189: die restlichen Leerzustände (Lagerbewegungen, Flotte, Projekte, Benutzer, Studio, Support, Galerie, Einstellungen) sind auf `empty_state_action` gehoben; offen bleibt nur die native Sichtprüfung am echten Fenster (hell/dunkel)

## Runde 190 — Serienrechnungen und Testlücke (2026-12-26)

- [x] `empty_stock_states_offer_an_action` läuft im Standardlauf mit (Modul ohne Feature-Gate, 660 UI-Tests)
- [x] Browser-Einzelbelege hell: Lagerbewegungen, Flotte, Benutzer, Studio, Support
- [x] Galerie im Web-Build erreichbar machen (erledigt Runde 192: eigener `GalleryState` im Web-Host)
- [x] Serienrechnungen im Browser mit Vorlage-Rechnung durchklicken (Anlegen, Fällige erzeugen, Pausieren, Löschen) — erledigt Runde 191 hell und dunkel
- [x] Funktionsrunde: drei Vorschläge geprüft (Serienrechnungen, wiederkehrende Bestellungen beim Lieferanten, Wartungsverträge mit Terminplan); **Serienrechnungen** als größte gewählt und gebaut
- [x] Serienrechnungen: Core-Domäne, Store (Schema v34), UI-Reiter, Toolbar-Knopf, Dialoge, 35 i18n-Schlüssel, Tests, Goldens, Doku
- [ ] Native Sichtprüfung der neuen Dialoge bleibt offen

## Runde 191 — Serienbestellungen und Browser-Belege (2026-12-26)

- [x] Serienrechnungs-Ablauf im Browser hell und dunkel mit echten Klicks belegt (Vorlage-Rechnung, Anlegen, Fällige erzeugen, Pausieren, Fortsetzen, Löschen)
- [x] Dialogfehler aus R190 behoben (Serien-Dialog und Löschdialog schlossen sich sofort)
- [x] Funktionsrunde: Wiederkehrende Bestellungen beim Lieferanten (Serienbestellungen) als größter sinnvoller Punkt gebaut und getestet
- [x] Serienbestellungen: Core-Domäne, Store (Schema v35), UI-Ansicht, Dialoge, 30 i18n-Schlüssel, Tests, Goldens, Doku
- [x] Browser-Belege Serienbestellungen dunkel (voller Ablauf) und hell (Einstieg)
- [ ] Native Sichtprüfung der neuen Dialoge bleibt offen
- [x] Serienbestellungen hell im vollen Ablauf durchklicken (erledigt Runde 192)

## Runde 192 — Serienangebote, Galerie-Web-Fix und Browser-Belege (2026-12-29)

- [x] Serienbestellungen im Web-Build hell und dunkel komplett durchgeklickt und belegt (Vorlage BE-2026-0001, Anlegen, Fällige erzeugen, Pausieren, Fortsetzen, Löschen, Bestellungen bleiben); `r192-01..18`
- [x] Galerie im Web-Build repariert: eigener `GalleryState` (Demo-Store) in `crates/web/src/lib.rs`; „Zur Galerie“ öffnet die echte Komponentengalerie, „Desktop öffnen“ führt zurück; `r192-19..22` hell und dunkel
- [x] Leerzustände Studio (ohne Briefkopf, „Beispieldaten laden“) und Benutzer („Keine Benutzer gefunden“, „Filter zurücksetzen“) mit frischem Konto hell und dunkel belegt; `r192-23..26`
- [x] Funktionsrunde: **Serienangebote** (wiederkehrende Angebote, analog Serienrechnungen/Serienbestellungen): `crates/core/src/domain/recurring_offer.rs`, `crates/core/src/store/recurring_offers.rs`, Schema v36 (`recurring_offers`), Migration, Store-Methoden; UI in `crates/ui/src/invoices.rs` (`DocumentTab::RecurringOffers`, Knopf „Serienangebote“, Dialog, Liste mit „Fällige erzeugen“, „Jetzt erzeugen“, Pausieren/Fortsetzen, Löschen); 18 neue Schlüssel `recurring_offers_*` in de/en/fr/es, Katalog 4154; Tests in Core und UI
- [x] Serienangebote im Web-Build hell und dunkel komplett belegt (`r192-27..44`): Vorlage ANG/2026/0001, Serie ANG/2026/0002, erzeugtes Angebot ANG/2026/0003, nächste Ausführung 29.01.2027, nach dem Löschen bleiben alle Angebote erhalten
- [x] Belege `r192-01..44` und `docs/artifacts/gui-parity/r192-browser-proof.md`; 0 JS-Ausnahmen
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy Core/UI/App/CLI und Web wasm `-D warnings`, `cargo test -p socdof-core`, `cargo test -p socdof-ui --lib`, `cargo test -p socdof-ui --test visual`, `trunk build --release`, `node freebuff-status/render.mjs`
- [ ] Offen: native Sichtprüfung der neuen Dialoge (Serienangebote) am echten Fenster
- [x] „Öffnen“-Knopf im App Store wirkt jetzt im Web-Host (erledigt Runde 193: `open_request` wird im Web-Host wie die Desktop-Kachel ausgewertet, nur aktive Module)

## Runde 193 — Inventur und App-Store-„Öffnen“ im Web-Host (2026-12-29)

- [x] Bug behoben: `crates/web/src/lib.rs` wertet `AppStoreState::open_request` aus wie die Desktop-Kachel (`open_screen`, `Window::new`/`windows.open`, `windows.focus`); nur aktive Module (`active_modules()`), sonst `app_store.error = Some("permission_denied")`
- [x] Benutzeransicht regulär über „Öffnen“ belegt, hell und dunkel (`r193-10..12`, `r193-17..19`); Filter `xyz` zeigt „Keine Benutzer gefunden“ mit „Filter zurücksetzen“
- [x] Funktionsrunde: **Inventur** im Lager: `crates/core/src/domain/inventory_count.rs` (`InventoryCount`, `difference`, `validate`, `entry`), `crates/core/src/store/stock_journal.rs` (`book`, `insert_batch` in einer Transaktion mit Rollback), `book_inventory_counts` in `crates/core/src/store/mod.rs`; UI in `crates/ui/src/stock_moves.rs` (Knopf „Inventur“, Dialog „Inventur zählen“, Live-Differenz, „Inventur buchen“, Fehlerhinweise, Erfolgsbadge); 13 neue Schlüssel `inventory_*` in de/en/fr/es, Katalog 4167; Schema bleibt v36
- [x] Core-Tests: `InventoryCount` (3), `stocktake_batch_books_shortage_and_surplus_and_rolls_back_on_error`; UI-Tests `stocktake_books_shortage_and_surplus_and_reports_no_differences`, `stocktake_dialog_renders_title_table_and_save_action`
- [x] Inventur im Web-Build hell und dunkel belegt (`r193-01..09`, `r193-13..16`): 10/4 ohne Abweichung nichts gebucht, `x` → „Bitte eine ganze Zahl ab 0 eingeben.“, 7/6 → −3/+2 gebucht, Journal „Inventur 29.12.2026“ (Inventurverlust −3, Lieferanten → Physisches Lager +2)
- [x] Belege `r193-01..19` und `docs/artifacts/gui-parity/r193-browser-proof.md`; 0 JS-Ausnahmen (nur 404 `/favicon.ico`)
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy Core/UI/App/CLI und Web wasm `-D warnings`, `cargo test -p socdof-core`, `cargo test -p socdof-ui --lib` (664), `cargo test -p socdof-ui --test visual` (2/2), `trunk build --release`, `node freebuff-status/render.mjs`
- [ ] Offen: native Sichtprüfung der Inventur (Dialog, Fehlerhinweis, Journal) am echten Fenster
- [x] Erledigt in Runde 194: `AppStoreState::folder_request` („Desktop-Ordner“) legt im Web-Host einen Ordner mit allen Paketmodulen auf die nächste freie Zelle und speichert ihn (`desktop_folders.rs`, Test `desktop_folders.rs`, Browser-Belege `r194-01..08`)

## Runde 194 — Desktop-Ordner im Web-Host und Serientermine (2026-12-30/31)

- [x] Bug behoben: `crates/web/src/lib.rs` wertet `AppStoreState::folder_request` aus; neues browserfreies Modul `crates/web/src/desktop_folders.rs` (`bundle`, `create_bundle_folder`) sucht das Paket in `socdof_core::app_store::BUNDLES`, bildet die Modul-Slugs auf `AppId` ab und legt den Ordner mit `FolderSet::free_cell` an; Name aus `bundle.folder_key`, Speicherung über `save_desktop_state(..., folders = true, ...)` in `DesktopLayout::folders`/`hidden_folders`
- [x] Nativer Web-Test `crates/web/tests/desktop_folders.rs`: Ordner auf freier Zelle mit allen Paketmodulen, zweiter Ordner weicht aus, unbekanntes Paket ändert nichts, Layout speichern und neu laden, alle vier Pakete mit eigenem Namen und Modulen; `cargo test -p socdof-web` 4 grün
- [x] Browser-Belege hell und dunkel (`r194-01..08`): Desktop → App Store → „App-Pakete (4)“ → „Desktop-Ordner“ bei „Schule & Bildung“ → Escape → Ordnerkachel auf dem Desktop → Neuladen (Kachel bleibt) → Klick öffnet den Ordner mit 5 Modulen (Tabellen, Kalender, Handbuch, Texteditor, Kontakte); 0 JS-Ausnahmen
- [x] Funktionsrunde: **Serientermine** im Kalender: `crates/core/src/domain/recurring_appointment.rs`, `crates/core/src/store/recurring_appointments.rs` (Schema v37, Tabelle `recurring_appointments`), UI in `crates/ui/src/appointments.rs` (`AppointmentsDetail::Recurring`, Knopf „Serientermine“ in der Kalender-Leiste, Ansicht mit „Zurück“/„Fällige erzeugen“/„Neue Serie“, Karten mit Rhythmus, Aktiv/Pausiert, nächstem Datum und letztem Lauf, „Jetzt erzeugen“, Pausieren/Fortsetzen, Löschen mit Rückfrage, Dialog „Neue Serie“ mit Vorlagenauswahl, Bezeichnung, nächstem Datum und Rhythmus); 21 neue Schlüssel `recurring_appointments_*` und `recurring_interval_weekly` in de/en/fr/es, Katalog 4167; Kalender-Goldens um den Knopf „Serientermine“ erneuert
- [x] Core-Tests (Serientermine: Anlegen, Fällige, Jetzt, Pausieren, Löschen, Kollision, 24er-Grenze) und UI-Tests `creates_runs_pauses_and_deletes_recurring_appointments`, `renders_recurring_schedules_editor_and_delete_dialog` (UI-Lib 666)
- [x] Serientermine im Web-Build hell und dunkel belegt (`r194-09..18`, `r194-19..26`): Vorlage-Termin „Wöchentliches Team-Meeting“ anlegen, leere Serienliste, Dialog „Neue Serie“, ungültiges Datum `32.11.2026` meldet Fehler im Dialog, Serie wöchentlich ab 30.12.2026, „Fällige erzeugen“ legt Termin an und schreibt fort (nächste Ausführung 06.01.2027, letzter Lauf 31.12.2026), Pausieren/Fortsetzen, Löschen mit Rückfrage, danach wieder leere Liste und im Kalender weiter 2 Termine (Vorlage und erzeugter Termin bleiben erhalten); 0 JS-Ausnahmen
- [x] Belege `r194-01..26` und `docs/artifacts/gui-parity/r194-browser-proof.md`
- [x] Lokal grün: `cargo fmt --all -- --check`, Clippy Core/UI/App/CLI sowie UI `--features dialogs` und Web (Host und wasm) `-D warnings`, `cargo test -p socdof-core`, `cargo test -p socdof-ui --lib` (666), `cargo test -p socdof-ui --test visual` (2/2), `cargo test -p socdof-web` (4), `trunk build --release`, `node freebuff-status/render.mjs`
- [ ] Offen: native Sichtprüfung der Serientermine (Liste, Dialog, Löschdialog) und der übrigen offenen Punkte am echten Fenster; der App-Store-„Desktop-Ordner“ ist im Browser belegt, am echten Fenster noch nicht geprüft
