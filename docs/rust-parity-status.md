# Rust-Edition: was steht, was fehlt (Stand 2026-12-31)

Diese Datei ist die kurze Gesamtübersicht über die Portierung von `SOCDOF - TS/` nach `crates/`.
Sie ergänzt die Detaildokumente:

- [`rust-functional-parity-inventory.md`](rust-functional-parity-inventory.md) — Datei-für-Datei-Inventar und Audit-Notizen
- [`RUST_MIGRATION.md`](../RUST_MIGRATION.md) — chronologisches Änderungsprotokoll, §15 = GUI-Parität
- [`settings-rust-parity.md`](settings-rust-parity.md), [`accounting-rust-parity.md`](accounting-rust-parity.md), [`contacts-rust-parity.md`](contacts-rust-parity.md) — Bereichs-Audits
- `docs/parity/` — TS/Rust-Bildpaare mit Pixel- und SSIM-Messung
- `docs/artifacts/gui-parity/` — native egui-Szenen (Light/Dark) je abgeschlossenem Punkt

## Legende

| Kennzeichnung | Bedeutung |
|---|---|
| **1:1** | Verhalten, Optik, Tastatur und Persistenz gegen die TS-Vorlage geprüft; Bildbeleg und Tests vorhanden |
| **funktional** | Portiert und getestet, aber noch kein abgeschlossener optischer Vergleich |
| **offen** | In der Rust-Edition nicht vorhanden oder nur teilweise vorhanden |
| **Abweichung** | Bewusst anders, weil egui/Plattform es nicht hergeben (begründet) |

## 1. Was 1:1 fertig ist

> **Runde 191 (2026-12-26).** **Serienbestellungen** im Einkauf sind fertig: `RecurringPurchase` mit Intervall, Entwurfsbestellung je fälliger Periode, Fortschreibung, sofortige Ausführung, Pausieren/Fortsetzen, Löschen; Schema v35, Nummernkreis `BE-YYYY-NNNN`, 30 neue Schlüssel, Katalog 4136. Der volle Serienrechnungs-Ablauf ist im Browser hell und dunkel belegt; der Fehler aus R190 (Dialog schloss sich sofort) ist behoben. 0 JS-Ausnahmen, Goldens der Einkaufs- und Serien-Szenen aktualisiert.
>
> **Runde 190 (2026-12-26).** **Serienrechnungen** sind fertig: `RecurringInvoice` mit Intervall (monatlich/vierteljährlich/jährlich), Monatsende-Klemmung, Entwurfsrechnung je fälliger Periode, Fortschreibung, sofortige Ausführung, Pausieren/Fortsetzen, Löschen; Schema v34; Rechnungen-Toolbar und -Reiter. Testlücke geschlossen (660 UI-Tests im Standardlauf), 7 Rechnungs-Goldens aktualisiert, Katalog 4106, Browser-Belege `r190-*`, 0 JS-Ausnahmen. Galerie im Web-Build nicht erreichbar.
>
> **Runde 189 (2026-12-26).** Die restlichen Leerzustände in Lagerbewegungen, Flotte, Projekte,
> Benutzer, Studio, Support, Galerie und Einstellungen nutzen `empty_state_action` mit Satz und
> Aktion; die Browser-Lücken aus Runde 188 (Berichte, Angebote, Einkauf hell) sind geschlossen.
> 658 UI-Tests, `--test visual` 2/2 grün (Goldens unverändert), Belege `r189-*` hell/dunkel und
> `r189-browser-proof.md`, 0 JS-Ausnahmen.

> **Runde 188 (2026-12-26).** Spezial-Controls in Textwerk, Widgets und Restaurant nutzen den
> gemeinsamen Baustein `components::custom_control` (Fokusring, Enter/Space, weicher Hover-Verlauf);
> Leerzustände in Einkauf, Rechnungen, Angebote und Berichte haben Aktionen; Golden-Snapshots neu
> erzeugt (124 Dateien) und `--test visual` ist grün und im Gate. 2 neue Texte (Katalog 4071),
> 1 neuer UI-Test (658 gesamt), Belege `r188-*` hell/dunkel und `r188-browser-proof.md`,
> 0 JS-Ausnahmen. Offen bleiben native Sichtprüfung und weitere Leerzustände ohne Aktion.

> **Runde 187 (2026-12-26).** Optik- und Bedienrunde quer durch die App: gemeinsame Tab-Leiste
> (Primary/Ghost, 40 px, Radius 12, 4 px Abstand) in allen Hauptmodulen und Einstellungen,
> Dialogbreiten-Tokens (Bestätigung 420 / Formular 560 / breit 720), neuer Leerzustand-Baustein mit
> Aktion in Therapie, Schnellabrechnung, Produkte, App Store, Kontakte, Termine und Dashboard,
> Tastaturfokus und weiche Hover-Übergänge für Flotten-Tabs und Textaktionen. 1 neuer Text
> (Katalog 4069), 1 neuer UI-Test (657 gesamt), Belege `r187-*` hell/dunkel und
> `r187-browser-proof.md`, 0 JS-Ausnahmen. Offen bleiben native Sichtprüfung und die restlichen
> Spezial-Controls/Leerzustände ohne Aktion.

> **Runde 186 (2026-12-26).** Das **Steuerberater-Kassenbuch** exportiert die saubere
> Monatsdruckansicht jetzt als DIN-A4-PDF (`PDF (Monat)`): Core-PDF-Schreiber, Aussteller, Zeitraum,
> Kennzahlen, Tabelle, Seitenumbruch und Fußzeile; Browser-Download
> `Kassenbuch_<Aussteller>_<Jahr>_<Monat>_<Monat>.pdf`, Badge „PDF gespeichert“. 2 neue Texte
> (Katalog 4068), 1 neuer UI-Test (656 gesamt), Belege `r186-*` hell/dunkel samt heruntergeladener
> PDF und `r186-browser-proof.md`, 0 JS-Ausnahmen. Offen bleibt nur die native Sichtprüfung.

> **Runde 185 (2026-12-26).** Das **Steuerberater-Kassenbuch** der Therapiepraxis ist vollständig:
> manuelle Buchungen bearbeiten und nach Rückfrage löschen (Kennzahlen, Endbestand und Journal
> sofort aktuell), saubere Monats-Druckansicht ohne Bedienelemente, Ausstellername editierbar und
> persistiert. `LedgerTransaction` trägt dafür `journal_id`. 22 neue Texte (Katalog 4066),
> 2 neue UI-Tests (655 gesamt), Belege `r185-*` hell/dunkel und `r185-browser-proof.md`,
> 0 JS-Ausnahmen. Offen: native Sichtprüfung und optionaler PDF-Export der Druckansicht.

> **Runde 184 (2026-12-26).** Die Therapiepraxis hat jetzt das **Steuerberater-Kassenbuch**
> der Vorlage: neuer Reiter „Steuerberater“ mit Jahres-/Monatswechsel, Kennzahlen, Tabelle,
> Suche und Konto-Filter, manuellen Buchungen als echte Journaleinträge, Anfangssaldo je Jahr
> (persistiert, geteilt mit der Buchhaltung), CSV-Monats- und Excel-Jahresexport. Die Daten kommen
> aus dem gemeinsamen Kern `tax_advisor_ledger` (Praxis-Honorare, Kilometergeld, Rechnungen, POS,
> Einkäufe, Journal). 44 neue Texte in de/en/fr/es (Katalog 4044), 4 neue UI-Tests (653 gesamt, inklusive Escape vom Reiter),
> Belege `r184-*` hell/dunkel und `r184-browser-proof.md`, 0 JS-Ausnahmen. Offener nächster Teil:
> manuelle Buchungen im Kassenbuch bearbeiten/löschen, Druckansicht und Ausstellername.

> **Runde 183 (2026-12-25).** Konsistenz-Weg fortgesetzt: **Dashboard** nutzt in den Karten
> „Letzte Rechnungen“ und „Letzte Lagerbuchungen“ jetzt den gemeinsamen Leerzustand
> `components::empty_state` mit Symbol, Titel und Hinweis (der eigene `card_empty`-Helfer ist weg,
> der CTA bleibt). Der **Texteditor** ist der letzte Modul-Ausreißer bei den Rückmeldungen und
> zeigt Erfolg und Fehler als gemeinsames Badge (Success/Danger) wie alle anderen Module. Keine
> neuen Texte (Katalog 4000), 1 neuer UI-Test (649 gesamt), Belege `r183-dashboard-empty-*` und
> `r183-editor-saved-*` hell/dunkel sowie `r183-browser-proof.md`, 0 JS-Ausnahmen.

> **Runde 182 (2026-12-25).** Kopfzeilen und Rückmeldungen zwischen den Modulen angeglichen:
> **Projekte** trägt jetzt wie die Vorlage den Chip „Portfolio & Abrechnung“ und die Aktionen
> „Neues Projekt“ (immer) sowie „Aufgabe hinzufügen“ (Kanban, sobald Projekte existieren) in der
> Kopfkarte; die doppelten Knöpfe darunter sind weg, der Leerzustand nutzt `components::empty_state`
> mit CTA. **Einkauf** nutzt denselben Leerzustand mit `purchases_empty_hint`. Projekte, Flotte und
> App Store zeigen Erfolg und Fehler als gemeinsames Badge (vorher lose Textzeile) wie alle anderen
> Module. Neuer Text `projects_badge` (Katalog 4000), 2 neue UI-Tests (648 gesamt), Belege
> `r182-projects-*`, `r182-purchases-*`, `r182-appstore-badge-*` hell/dunkel und
> `r182-browser-proof.md`, 0 JS-Ausnahmen.

> **Runde 181 (2026-12-25).** Die zwei Browser-Lücken aus Runde 180 sind belegt: das komplett
> leere Lager ohne Artikel zeigt hell und dunkel „Bestände (0)“ mit „Noch keine Artikel im
> Lager.“ und „Lagerbewegungen“ mit „Noch keine Lagerbewegungen“ (`r181-stock-empty-*`,
> `r181-stock-empty-journal-*`). Die Startmenü-Footer sind per Tab und Enter belegt (Power →
> Theme → Vollbild): Energie-Flyout öffnet, Thema wechselt, Vollbild wird aktiv; der globale
> Enter-Handler der App-Suche greift nur noch bei fokussiertem Suchfeld, vorher startete Enter
> auf dem Footer die erste App. Test `start_menu_footer_buttons_work_with_tab_and_enter`.
> Der Avatar-Upload der Einrichtung nutzt im Web ein echtes Datei-Eingabefeld (`file_pick::pick_image_file`,
> `FileReader` → `ArrayBuffer`), speichert das Profilbild am Konto und zeigt es nach dem Neuladen
> auf Anmeldebildschirm und Kontokachel; Tests `setup_avatar_from_the_browser_picker_is_saved_and_shown_after_reload`,
> `picked_image_is_handed_over_once`. Keine neuen Texte (Katalog 3999), 646 UI-Tests gesamt,
> Belege `r181-*` hell/dunkel und `r181-browser-proof.md`, 0 JS-Ausnahmen.

> **Runde 180 (2026-12-25).** Das Lager-Modul ist vollständig: „Bestände (n)“ zeigt Artikel,
> SKU, Bestand, Mindestbestand und Status (mobile Karten, Leerzustand ohne Artikel und bei
> leerer Suche), die gemeinsame Suche findet Artikel, Beleg und lokalisierte Ortsnamen, das
> Journal trennt „keine Buchungen“ von „keine Treffer“. Zu wenig Bestand wird inline im offen
> bleibenden Buchungsdialog mit aktuellem Bestand gemeldet; Eingaben bleiben, Korrektur klappt.
> Im Startmenü sind angeheftete Kacheln, Download-Karte und Schnellzugriffe per Tab erreichbar
> und lösen mit Enter/Space aus. 9 neue Texte in de/en/fr/es (Katalog 3999), 3 neue UI-Tests
> (643 gesamt), Belege `r180-*` hell/dunkel und `r180-browser-proof.md`, 0 JS-Ausnahmen.

> **Runde 179 (2026-12-25).** Das Startmenü hat jetzt die Karte „SOCDOF Desktop herunterladen“
> (öffnet die GitHub-Releases) und die vier Schnellzugriffe `DE`, `Handbuch`, `GitHub`, `Feedback`;
> Sprache öffnet das Sprachmodal, Handbuch das Dokumentationsfenster (Titel „Handbuch“), GitHub
> die Repository-Seite, Feedback das Feedback-Fenster. Das Startmenü schließt bei jedem Ziel.
> Das Handbuch ist als App auf Desktop und Startmenü verfügbar; Fenstertitel fallen auf die
> Übersetzung zurück, wenn eine App nicht angeheftet ist. Die Kachel `Lager` öffnet ein eigenes
> Modul „Lagerbewegungen“ statt des Produktjournals; Escape schließt zuerst den Buchungsdialog,
> dann das Fenster, und die Palette „Neue Lagerbuchung“ öffnet in Web das Formular. 3 neue Texte
> in de/en/fr/es in `UI_KEYS` (Katalog 3990), 3 neue UI-Tests (640 gesamt), Belege `r179-*`
> hell/dunkel und `r179-browser-proof.md` mit echten Klicks/Tastendrücken und 0 JS-Ausnahmen.

> **Runde 178 (2026-12-25).** Die zwei offenen Browser-Wege des Kontakt-Verlaufs sind belegt:
> Enter auf Rechnungs- und Fahrtzeile öffnet Rechnung bzw. Fahrt, „In Liste zeigen“ filtert
> Rechnungen und Fahrtenbuch mit dem Suchtext; hell und dunkel (`r178-enter-*`, `r178-list-*`).
> Dabei behoben: egui hielt parallel einen Hintergrund-Knopf fokussiert und Enter löste dessen
> Klick aus; `FocusState::begin_frame` verwirft fremden egui-Fokus bei Tab und Enter/Space,
> fokussierte Textfelder behalten ihn. Die Einrichtung ist mit einem frischen Konto im Browser
> durchgespielt: Deutsch, Dunkel und Nordic Teal kommen als Konto-Vorlieben an und bleiben nach
> Anmeldung und Neuladen (`r178-fresh-*`). Vorher fehlte der Akzent, weil die Host-Schleifen die
> Auswahlen schon in den Vorschau-Schritten entnommen; jetzt bleiben sie bis zum Sitzungsstart.
> 2 neue UI-Tests (637 gesamt), Belege `r178-*` und `r178-browser-proof.md`.

> **Runde 177 (2026-12-24).** Die Kontakt-Detailansicht hat einen Bereich „Verlauf“: Rechnungen,
> Angebote und Fahrten des Kontakts, chronologisch absteigend, je Zeile Typ, Nummer, Datum,
> Betrag und Status. Fahrten zählen über `trip.contact_id` oder `vehicle.contact_id`; der
> Fahrt-Betrag ist die km-Pauschale, die Nummer das Kennzeichen. Vier Kennzahlen (Gesamtumsatz
> aus bezahlten Rechnungen, offene Beträge aus versendeten und überfälligen Rechnungen, Anzahl
> Rechnungen, letzte Aktivität) zählen mit dem Bewegungs-Set hoch, Reduced Motion zeigt sofort
> den Endzustand. Klick oder Enter öffnet den Datensatz, „In Liste zeigen“ öffnet die Liste mit
> dem Suchtext der Nummer bzw. des Kennzeichens; ein leerer Kontakt zeigt einen klaren Hinweis.
> Empfänger-Snapshots beim Anlegen von Rechnung und Angebot sind per Pflichttest abgesichert.
> 16 neue Texte in de/en/fr/es (Katalog 3.987), 2 neue Core- und 3 neue UI-Tests (635 gesamt).
> Belege hell/dunkel `r177-*` (Verlauf mit Daten, alle Zeilen, leerer Zustand, „In Liste zeigen“,
> geöffnete Rechnung) und `r177-browser-proof.md`; Klick, „In Liste zeigen“ (Angebot) und
> leerer Zustand sind im Browser belegt, Enter und die übrigen Listenwege per Test.

> **Runde 176 (2026-12-23).** Die Berichte zeigen ein Jahres-Verlaufsdiagramm für Einnahmen und
> Ausgaben über zwölf Monate: zwei Linien mit Fläche, Achsen mit Monatsnamen und Beträgen,
> Legende, Hover-Callout, Pfeiltasten nach Klick und eine Monatstabelle mit denselben Werten.
> Datenquelle sind die Netto-Buchungen der Buchhaltung; Monate ohne Buchung bleiben Lücken und
> werden nicht verbunden, echte Nullen bleiben Nullen. Jahresauswahl über ‹/› und Auswahlfeld
> (aktuelles Jahr ± zwei Jahre), Kennzahlenzeile (Summe Einnahmen, Summe Ausgaben, Saldo, bester
> Monat) mit Hochzählen, Linien-Reveal per `appear`, Reduced Motion sofort im Endzustand.
> Einnahmen durchgezogen mit Kreis, Ausgaben gestrichelt mit Raute. Leeres Jahr zeigt einen
> Hinweis. 19 neue Texte in de/en/fr/es (Katalog 3.971), 3 neue Core- und 3 neue UI-Tests
> (632 gesamt). Belege hell/dunkel `r176-*` (Diagramm mit Daten, Monatstabelle, Jahreswechsel,
> Auswahlfeld, leerer Zustand) und `r176-browser-proof.md`.

> **Runde 175 (2026-12-23).** Globale Befehlspalette: Strg+K (Windows/Linux) und Cmd+K (macOS)
> öffnen sie überall, dazu ein sichtbarer Suchknopf in der Kopfleiste (Modultitelbar und
> Web-Fenstertitel). Sie durchsucht Kontakte, Rechnungen, Angebote, Artikel/Lager, Fahrten und
> Projekte mit Typ-Kennzeichnung, Name/Nummer und Zusatzinfo; Relevanz sortiert exakte Nummer vor
> Namensanfang vor Teiltreffer, leere Eingabe zeigt Vorschläge, keine Treffer einen Hinweis mit
> Vorschlag. Pfeiltasten/Enter/Escape mit Fokus in der Palette; Enter springt direkt zum Datensatz
> in allen sechs Modulen. Ein-/Ausblenden mit dem Bewegungs-Set (0,18 s, Fade plus Versatz),
> Reduced Motion sofort; Dialog-Schließzustand und Scrim bleiben unverändert. 9 neue Texte in
> de/en/fr/es (Katalog 3.952), 4 neue Tests (629 gesamt). Belege hell/dunkel `r175-*` (Treffer,
> Tastaturauswahl, leerer Zustand, Datensatzsprung) und `r175-browser-proof.md`.

> **Runde 174 (2026-12-23).** Schließzustand und Meldungen: Vordergrund-Dialoge und Picker
> (Select, Menü, Datum) blenden beim Schließen mit Fade und minimalem Nach-unten-Gleiten aus;
> der Zustand bleibt über einen kleinen Exit-Takt in `motion.rs` bis zum Ende erhalten, die
> Karte ist währenddessen deaktiviert, Aufräumen und Pending-Aktionen (Löschen, Storno,
> Validierung) laufen erst danach bzw. bleiben bei Fehlern offen. Toasts gleiten sanft von links
> herein, stapeln sich ohne Überdeckung, blenden mit Fade aus, pausieren die Auto-Ausblendung
> bei Hover und schließen per Klick. Reduced Motion liefert sofort dieselben Endzustände.
> Belege hell/dunkel `r174-*` (Ausblenden-Zwischenbild, Toast-Stapel, Reduce-Vergleich) und
> `r174-browser-proof.md`.

> **Runde 173 (2026-12-23).** Bewegung, Dialog-Animation, Zahlen und Diagramme: zentrales
> Bewegungs-Set in `crates/ui/src/motion.rs` (120/180/240 ms, `ease_out_cubic`), Dialoge und Picker
> blenden mit Fade und minimalem Hochschieben ein (Escape/Klicks sofort), Kennzahlen und Summen
> zählen kurz hoch, Status- und Projektbalken wachsen beim ersten Anzeigen. „Bewegung reduzieren“
> über Systemerkennung (Linux/Windows/macOS, Web `prefers-reduced-motion`, Env
> `SOCDOF_REDUCE_MOTION=1`) und Schalter in den Einstellungen (4 Sprachen, Katalog 3.943);
> `headless_context` setzt reduced für Tests. Belege hell/dunkel `r173-*` inklusive
> Zwischenbildern und Reduce-Motion-Vergleich, `r173-browser-proof.md`; offen: Ausblenden der
> Dialogkarte beim Schließen.

> **Runde 172 (2026-12-23).** Dialog-Layer behoben und Angebotsvorschau mit Druck ergänzt:
> `modal_foreground` gab Scrim und Dialogkarte dieselbe ID/Schicht (`Order::Foreground`); nach
> Schließen und Wiederöffnen sortierte der geteilte Scrim über die Karte und fing Mausklicks ab
> (Escape ging weiter). Jetzt hat jeder Dialog einen eigenen Scrim je Titel, immer gemeinsam mit der
> Karte sichtbar, Regressionstest `a_reopened_foreground_dialog_takes_pointer_clicks_again`. Die
> Angebotsliste hat je Angebot „Vorschau“: Vordergrunddialog mit `ANG/…`, Datum, „Gültig bis“,
> Status/Rechnungsverweis, eingefrorenem Empfänger-Snapshot, Positionen, Summen und Notiz; „PDF
> speichern“ schreibt das PDF (`offer_print::offer_pdf`). 12 neue Texte in de/en/fr/es (Katalog
> 3.942), drei neue Tests (613 UI-Tests). Belege hell/dunkel: `r172-*` inklusive Vorher/Nachher des
> blockierten Dialogs, `r172-browser-proof.md`; Handprüfung Schritt 14 in
> `docs/fuer-strudelgame-offen.md`.

> **Runde 171 (2026-12-23).** Angebot → Rechnung: Die Rechnungsliste hat den Knopf „Angebote“ und
> eine Dokumentenliste mit Angeboten (Nummernkreis `ANG/YYYY/NNNN`, Chips Alle/Entwurf/Übernommen,
> Suche, Editor). Bei einem Entwurf legt „In Rechnung umwandeln“ atomar eine neue Rechnung mit
> Positionen, Mengen, Preisen, Texten und dem eingefrorenen Empfänger-Snapshot an; die Rechnung
> bekommt die nächste Nummer aus `INV/YYYY/NNNN`, die Angebotsnummer bleibt. Das Angebot zeigt
> danach „In Rechnung übernommen“ mit Verweis auf die Rechnungsnummer; ein zweites Umwandeln und
> Angebote ohne Positionen werden abgelehnt, ein Fehler beim Anlegen der Zielrechnung bleibt im
> Dialog sichtbar. Schema v33 (`offers`, `offer_lines`, `offer_recipient_snapshots`), 36 neue Texte
> in de/en/fr/es (Katalog 3.930), fünf neue UI-Tests (610 UI-Tests). Belege hell/dunkel: `r171-*`,
> `r171-browser-proof.md`; Handprüfung Schritt 13 in `docs/fuer-strudelgame-offen.md`.

> **Runde 170 (2026-12-22).** Flotte → Rechnung und Kilometersatz: „Aus Fahrtenbuch übernehmen“
> öffnet einen Vordergrund-Picker mit Fahrten (Datum, Strecke, Fahrzeug, Kontaktstatus,
> Preisvorschau) und fügt eine oder mehrere Fahrten als Positionen mit Datum, Strecke, Fahrzeug
> und dem gespeicherten Kilometersatz als Einzelpreis ein; der Satz ist als Preis eingefroren,
> spätere Änderungen verändern bestehende Rechnungen nicht. Der Kilometersatz steht in den
> Einstellungen (Abschnitt Allgemein, Standard 0,50 €/km, Vorschau in Profilwährung, `null` = kein
> Satz). Empfänger kommt aus dem Fahrtkontakt oder Fahrzeugkontakt; eine Fahrt ohne Kontakt lässt
> das Feld leer mit Hinweis. Leerzustände für leeres Fahrtenbuch und fehlenden Satz; Schema v32
> mit `contact_id` an Fahrzeug und Fahrt. 15 neue Texte in de/en/fr/es (Katalog 3.894), vier neue
> bzw. erweiterte Tests (605 UI-Tests). Belege hell/dunkel: `r170-*`, `r170-browser-proof.md`;
> Handprüfung Schritt 12 in `docs/fuer-strudelgame-offen.md`.

> **Runde 169 (2026-12-22).** Datenwege zwischen Lagern, Kontakten und Rechnungen: „Aus Lager
> übernehmen“ öffnet einen Vordergrund-Picker mit Artikelliste (Name/SKU, Preis, Bestand und
> Einheit) und fügt Artikel mehrfach als Position mit Preis und Menge ein; ohne Artikel erklärt
> der Picker den leeren Zustand. Das Rechnungsformular zeigt den gewählten Kontakt mit Name, Firma,
> Anschrift und USt-IdNr.; der Empfänger wird als Snapshot in `invoice_recipient_snapshots`
> (Schema v31) festgehalten, damit spätere Kontaktänderungen bestehende Rechnungen nicht
> verändern. Ohne Kontakte erscheint ein Hinweis, Speichern wird abgelehnt. Zwölf neue Texte in
> de/en/fr/es (Katalog 3.879), drei neue UI-Tests (602 gesamt). Belege hell/dunkel: `r169-*`,
> `r169-browser-proof.md`; Handprüfung Schritt 11 in `docs/fuer-strudelgame-offen.md`.

> **Runde 168 (2026-12-22).** Dunkles Design und Tastaturbedienung angeglichen: App-Store-Detail,
> Flottenformulare und Lagerjournal-Dialog liegen jetzt als `Order::Foreground`-Fläche sichtbar über
> dem Modulfenster, App Store und Flotte fangen den Tastaturfokus im Dialog und geben ihn nach
> Escape an den Auslöser zurück. `theme::contrast_text` wählt Weiß oder dunkle Tinte für
> Statusfüllungen (Danger/Warning/Success, aktive Chips, Icon-Kacheln); helle Palette auf WCAG AA
> nachgezogen, Test `palette_text_and_status_colours_keep_wcag_aa_contrast`. Belege hell/dunkel
> inklusive leerer Flotten- und Restaurantzustände: `r168-*`, `r168-browser-proof.md`.
> Offene Handgriffe: `docs/fuer-strudelgame-offen.md` (Schritt 10).

> **Runde 167 (2026-12-22).** Rechnung und Kontakt öffnen jetzt direkt einen Textentwurf im
> Editor: „Im Editor öffnen“ im Rechnungsdetail übergibt Nummer, Kontakt, Daten, Positionen,
> Summen und Notiz, im Kontaktdetail Anschrift, E-Mail, Telefon und Notizen. Dazu Konsistenz:
> App-Store-Detaildialog im Kartenradius, gemeinsame leere Zustände in Flotte und Restaurant,
> umbrechende Aktionszeile im Kontaktdetail für schmale Panels. Sieben neue Texte in de/en/fr/es
> (Katalog 3.867). Belege hell/dunkel: `r167-*`; UI-Tests 598 grün. Offene Handgriffe:
> `docs/fuer-strudelgame-offen.md` (neu Schritt 9).

> **Runde 166 (2026-12-22).** Die Oberfläche reagiert weicher: Ansichten blenden in 180 ms aus der
> Fensterfarbe ein, Knöpfe und Fensterknöpfe färben sich beim Überfahren in 100 ms ein, die
> schwebende Scrollleiste ist schmaler und länger und erscheint nur bei Hover/Scrollen. Textwerk
> und Editor sind verbunden: „Im Textwerk öffnen“ übergibt den Entwurf an den Ribbon-Editor
> (Titel und Text), „Im Editor speichern“ im Reiter „Datei“ legt ihn als Dokument in der Datenbank
> ab oder aktualisiert es; der Editor zeigt es danach in der Liste. Belege hell/dunkel: `r166-*`.
> Offene Handgriffe: `docs/fuer-strudelgame-offen.md`.

> **Runde 119 (2026-12-10).** Das Rechnungsformular endet wieder im Bogen: die Inhalts-Spalte
> lässt links und rechts 20 Punkte frei, und die grüne Karte „FatturaPA & SdI“ schneidet das
> PEC-Feld nicht mehr ab. In „Speicher & Backup“ stehen Datenbankgröße, Schema und Zeilenzahl
> jetzt mit Abstand nebeneinander. Das Dashboard läuft rechts nicht mehr aus dem Fenster:
> Kennzahlkarten, Schnellstart, Warnblock und Rechnungsbeträge enden in der Seite, und lange
> Kennzahl-Namen werden gekürzt. Details in [`feature-status.md`](feature-status.md).

> **Runde 118 (2026-12-10).** Acht Layoutfehler aus der Bild-für-Bild-Durchsicht sind behoben:
> Akzentfarben als Kachelraster und volle Sicherheitskarten (Einstellungen), Sitzungstabelle und
> Datum/Uhrzeit in der Therapie, Gerichtekacheln und Warenkorb in der Schnellkasse, Schnellmenü in
> voller Breite und lesbare Kopfzahlen im Restaurant, abgeschnittene Rechtschreibliste im Editor,
> gestapelte Positionszeile und schmale Summenkarte im Einkauf, Filterzeile im Kalender und
> überlappende Schrittzeile in der Einrichtung. Details und Prüfbefehle stehen in
> [`feature-status.md`](feature-status.md), Abschnitt „Änderungsprotokoll“.

### Shell und Desktop

| Punkt | Beleg |
|---|---|
| Taskbar (36×36-Buttons, transluzente Fläche, Suchpille, Task-View, Versions-Pille, Sekunden-Uhr, Overflow-Menü) | `rust-07`, `rust-31`…`rust-33` |
| Desktop-Icons: 48-px-Kacheln mit Akzent-Schatten, umbrechende Labels, Öffnen-Marker, freie Positionen, responsive Spalten | `rust-08`, `rust-31` |
| Desktop-Ordner: Mini-Vorschau (1/2/3–4 Apps, `+n`), Ordner-Modal (Starten, Entfernen, Umbenennen, Auflösen), Ziehen auf Ordner, Icon-auf-Icon-Zusammenführen | `rust-31`…`rust-33` |
| Desktop-Hintergrundmenü: Widgets, Haftnotiz, Task-View, Upload, Anordnen, Einrasten, App Store, Einstellungen, Vollbild; Datei-/Speicher-Tab im Ordner | `rust-34`, `rust-35` |
| Virtuelle Desktops und vollständige Task-Ansicht (Fenster je Desktop, Verschieben, Anlegen/Löschen/Umbenennen, `Ctrl+Alt+←/→`, `Ctrl+Shift+D`) | `rust-37`…`rust-40` |
| Sperrbildschirm (Uhr, Datum, Avatar, Passwortfeld, Wiederherstellungs-Hinweis, Kontowechsel-Kacheln) | `rust-02` |
| Ersteinrichtung: fünf Schritte (Willkommen, Konto, Erscheinungsbild, Apps, Abschluss), Sprachwahl, Kontotyp, Vorlagen, Passwortstärke, Swatches, Wallpaper-Upload | `rust-09` |
| Command Palette als Spotlight-Suche: 672-Punkte-Karte 80 Punkte unter dem Rand, Kopfzeile mit Lupensymbol/rahmenlosem Feld/Strg-K-Chip, Zeilen mit farbiger Kachel, Titel, Beschreibung und Chip, genau eine Akzentauswahl, Fußzeile „↑↓ Navigieren · Enter Auswählen · Esc Schließen“ mit „SOCDOF Spotlight“, Leerzustand mit Begriff, Datensätze ab zwei Zeichen; Toasts, gebündelte Source-Sans-3-Schriften, F11 / `Ctrl+K` / `Ctrl+L` / `Escape` | `rust-85`, `docs/parity` (Command Palette light/dark ≥98 %) |
| Fensterverwaltung mit gespeicherter Geometrie je Benutzer, 19 Launcher-Einträge als eigene Fenster; Modulfenster in der Referenzgröße (`app_window_rect`: 1140 × 750, min. 680 × 480, Rechner 380 × 560), Inhalt auf den Rahmen beschnitten | Tests in `crates/ui/src/desktop.rs`, `r101` |

### Einstellungen (16 Sektionen)

Anzeige, Allgemein, Zahlungen & Bankverbindung, Briefkopf, Sprache, Personalisierung, **Sound &
Lautstärke**, Sicherheit, Sicherung, Benutzer, Rollen, Updates, Portable, Tastenkombinationen.

- **Alle 15 Sektionen im Referenz-Kartenkopf** (2026-12-02): Jede Sektion beginnt mit Kachel,
  Titel, Beschreibung und Haarlinie wie `SettingsModule.tsx`; die Seitenkopfkarte über der
  Sektion ist entfernt. Text- und Auswahlfelder sind 34 Punkte hoch (Referenz `px-3 py-2
  text-xs`), die Suche in Benutzer/Rollen ebenso; im Telefonpanel stapeln die Feldpaare der
  Sektion Allgemein. Belege `settings-section-*-{desktop-light,desktop-dark,phone-light}.png`.
- **Personalisierung & Farben** (2026-12-05): Hintergrundbild-Unschärfe 0–30 px mit den Presets der
  Vorlage (0/6/14/24), Startmenü-Unschärfe 0–20 px, Taskbar-Tönung Standard/Akzent/Glas/Dunkel und
  Schriftgröße 90–150 %; gespeichert in `native_personalization_settings_v1`, beim Start gelesen und
  sofort angewandt. Die Schriftgröße skaliert die Textstile (`theme::apply_text_scale`), nicht den
  egui-Zoom — ein Zoom verkleinert auch den Punktraum, im Browser schob er Taskbar und Fenster aus
  dem Bild. Belege `r88-personalization-*.png`, `r88-start-menu-blur.png`.
- **Werksreset** (2026-12-05): echte Sektion mit Rückfrage statt gedimmter Zeile; setzt Theme,
  Skalierung, Nachtlicht, Such-/Kürzel-/Tray-Optionen, Ton und Personalisierung auf die Defaults der
  Vorlage zurück und lässt Portable-Ordner und `location.json` stehen. Beleg `r88-reset-*.png`.
- **Keine gedimmten Attrappen mehr** (2026-12-05): `NavEntry::Unavailable` und `unavailable_row`
  gelöscht; „Verbindungen“, „Kalender“ und die Windows-Zeile gibt es nicht mehr als Eintrag.
- **Sound & Lautstärke** (neu, 2026-11-27): Stummschalter, Master-Lautstärke mit Prozent-Pille,
  0 %/100 %-Enden, Schnellwahl 15/35/60/85/100 %, sofortiges Speichern, Telefon-Layout — `rust-41`.
- Anzeige-Skalierung (75–200 %) wird validiert, gespeichert und auf egui angewendet; Nachtlicht ist
  ein Fenster-Tint (keine OS-Farbtemperatur, siehe Abweichungen).
- Briefkopf: Logo, Betreff, Register-/Geschäftsführungsangaben, vier Fußzeilen-Spalten, Hintergrund,
  DIN-5008-Falzmarken — gespeichert; Rechnungs-PDF (Vorlagen-Schalter), Support-Ticket-PDF und
  Briefkopf-HTML zeichnen sie, Word-Dokumente enthalten keine Falzmarken.

### Anmeldung und Konten

- Login mit Konto-Auswahl, Sperren/Entsperren (`Ctrl+L`), Wiederherstellung über zwei Antworten
  (Argon2id, case-insensitiv), erzwungener Passwortwechsel beim ersten Login, Ersteinrichtung des
  ersten Administrators, Benutzer-/Rollenverwaltung.
- Sitzungen werden beim Passwortwechsel invalidiert; pro Benutzer getrennte Einstellungen,
  Icon-Positionen, Fenstergeometrie und Desktop-Layout.

### Daten und Exporte (funktional, mit Tests)

SQLite-Schema v18, Backups/Archive, CSV (Kontakte, Flotte, Buchhaltung, Journal, Stock-Moves),
vCard, iCal, PDF/DOCX-Erzeugung, FatturaPA, Z-Bericht, Mahnwesen.

### Funktionsblöcke vom 2026-11-27 (Fortsetzung)

- **FatturaPA/SdI-Inspektor** (Rechnungen): Dokumenttyp TD01/TD04/TD24, Empfängercode, PEC,
  Stempelsteuer, CUP/CIG, Schemaprüfung über `domain::fattura::validate`, XML-Vorschau und
  XML-Export mit SdI-Dateinamen (`IT<USt-IdNr.>_<Progressiv>.xml`) — Beleg `rust-42`.
- **Berichte-Export**: CSV (`Report::to_csv`, Semikolon, englische Spaltenköpfe) und A4-PDF
  (`Report::to_pdf`) über den Systemdialog — Beleg `rust-43`.
- **Einkauf mit Produktbezug**: Jede Bestellposition kann ein Katalogprodukt wählen; Beschreibung,
  Einkaufspreis und Steuersatz werden vorbelegt, der Wareneingang bucht den Bestand. Vorher blieb
  `product_id` immer leer, sodass der Wareneingang keinen Bestand verändern konnte — Beleg `rust-44`.
- **Schnellkasse `ios_billing`** (neu): fünf Tabs mit Speisen-CRUD (Kategorie, MwSt., Bestand,
  Beilagen mit Aufpreis/Vorauswahl), Warenkorb mit halb-auf gerundeten Netto-/Steuer-Summen, die
  drei Zahlarten der Vorlage (Bar mit Rückgeld, Karte, Apple Pay/NFC), Bon-Journal mit Detail und
  **Storno als Gegenbuchung** samt Bestandsrückbuchung, Tages-/Gesamtstatistik aus den gespeicherten
  Belegen, Kassen- und Fußzeilen-Einstellungen. Persistenz in SQLite-Schema v21 — Belege `rust-45`…`rust-47`.
- **POS/Kasse**: Kassenansicht mit Produktkacheln, Kategorie-Chips, Suche und Barcode-/SKU-Erfassung
  (Enter), Warenkorb mit Menge und Rabatt, Kundenwahl, Zahlarten mit Schnellbeträgen und Rückgeld,
  atomarem Checkout (Beleg + Lager + optionale Rechnung) und Z-Bericht mit Zahlarten-/Steuergruppen
  und `.txt`-Export statt `window.print()` — Schema v24, Belege `rust-50`.

## 2. Funktional fertig, optisch noch nicht abschließend verglichen

Diese Module laufen, haben Tests und eigene Fenster, sind aber noch nicht Bild-für-Bild gegen die
TS-Vorlage abgenommen:

Produkte (inkl. Journal/Stock-Moves), Projekte, Flotte, Restaurant, Buchhaltung, Einkauf,
POS/Kasse, Kalender, Benutzer, Editor, Textwerk, App Store, Support, Reports, Therapie.

Für Dashboard, Rechnungen, Kontakte, Einstellungen und Command Palette liegen bereits TS/Rust-Paare
mit ≥98 % Pixel-Übereinstimmung und ≥0,90 SSIM vor (`docs/parity`); die übrigen Modulpaare fehlen.

**Runde 101 (2026-12-07)**: Die Modulfenster selbst sind jetzt so groß wie in der Vorlage
(`openWindow`: 1140 × 750, mindestens 680 × 480, Rechner 380 × 560, zentriert mit 25-Punkt-Kaskade)
statt 680 × 460; App Store, Einstellungen, Dashboard, Kontakte und Kalender zeigen dadurch ihre
echten zweispaltigen Layouts. Der Fensterrumpf wird auf sein Inhaltsrechteck beschnitten, das
Startmenü schließt beim Öffnen einer App, und die zehn Handbuch-Kapitel samt fünf Kategorien sind in
allen vier Sprachen übersetzt (vorher standen dort rohe Katalogschlüssel). Belege
`docs/artifacts/gui-parity/r101-*`.

**Runde 102 (2026-12-07)**: Zwei Unterschiede aus den App-Bildern sind behoben — der Kalender
öffnet den heutigen Monat statt des Monats der Beispieldaten (`AppointmentsState::default` liest
`now_millis()`; Tests und Snapshot pinnen den Beispielmonat), und die Karte „Tageskalender &
Agenda“ im Widgets-Modul nennt Wochentag und Monat in der Sprache der Oberfläche (vorher fest
„Monday“/„DEC“). Die 88 Goldens sind vollständig neu erzeugt und geprüft (`--test visual` 2).

**Runde 82 (2026-12-04)**: Dashboard und Kontakte sind paarweise aufgenommen (896/432, hell/dunkel,
0 Konsolenfehler) und liegen auf dem Referenzaufbau (`docs/artifacts/gui-parity/r83-*`). Neu sind der
echte Datumswähler (`controls::date_field`) im Rechnungsformular und im benutzerdefinierten Zeitraum
sowie das Stammdaten-Hinweisband unter der Bedingung der Vorlage (Straße, PLZ/Ort und Steuer-ID oder
IBAN). Die Dashboard-Spalte „Letzte Lagerbuchungen“ ist seit Runde 131 geschlossen (`DashboardData::recent_moves`
aus `stock_journal_entries`). Bewusst offen: die kleinen Status-Icons der KPI-Fußzeilen.

## 3. Was noch offen ist

Bewusst nicht geplant: Drittanbieter- und Netzdienste (offline-first, Runde 152).

### Shell / Desktop

Keine offenen Punkte. Widgets-Modul (Katalog, Anpasser, Rechner, Notizen) und Studio-Schublade
(Briefkopf, Daten, Layout, Beispieldaten laden, Runde 154) sind vollständig; Taskbar-Blur,
OS-Tray/Autostart und die Studio-Reiter „Design“/„Buchhaltung“ stehen als bewusste Abweichungen in
§4.

### Einstellungen

Keine offenen Punkte. Sound-Katalog, Monitor-Layout und OS-Nachtlicht stehen als bewusste
Abweichungen in §4 (die Vorlage schreibt ebenfalls kein Monitor-Layout).

### Module

- [x] Buchhaltung: CSV-Bytes exakt wie die Vorlage (`export_business_accounting_csv`), Exporte im
Browser als Download statt Zwischenablage (Monatsjournal, Excel-XML, Buchungen; Runde 157),
Zeitzonen-Grenzen über `range_in_timezone`/`day_range_in_timezone` abgedeckt; Teilzahlungs-Sonderfälle
gibt es in der Vorlage nicht (Rechnungsmodell ohne Teilzahlungssaldo)
- [x] Kontakte: Dateinamen/MIME/Byte-Ausgabe wie die Vorlage (Export im Browser als Download,
Einzel-vCard `generate_vcard_text`/`vcard_file_name`, EML-Entwurf `contact_eml`), Trennzeichen-Erkennung
wie `contactImportExport.ts` (Komma, Semikolon, Tabulator) und Knöpfe „E-Mail-Entwurf“/„vCard“ in der
Detailansicht (Runde 157), echte Dateiauswahl zum Import im Browser mit Vorschau, Import und
sauberem Abbrechen bei leerer/kaputter Datei (`crates/ui/src/file_pick.rs`, Runde 158; Belege
`r159-*`), Batch-Dialog auf 360 px ohne Überlauf (Runde 159/160)
- [x] Flotte: CSV exakt wie `FleetModule.tsx` (`Fahrtenbuch_<Firma>_<Datum>.csv`, Zeitraum ohne
Anführungszeichen, übrige Felder gequotet ohne Escaping), Formular-Voreinstellungen „Betriebsstätte“/
`+25 km` und Fahrer-Rückfall „Fahrer“ (Runde 157); die Rechnungsübergabe `onOpenTripInvoice` ist in der
Vorlage unbenutzt
- [x] Restaurant: Bestell-, Küchen-, Abrechnungs- und Speisekartenablauf sind mit Klicks gegen eine
echte Datei-Datenbank im laufenden Programm belegt, inklusive Neustart (`socdof-ui-session`, Runde
115); Bon-Druck und Z-Bon-Druck als PDF mit Vorschau („Beleg drucken (PDF)“/„Z-Bon drucken (PDF)“,
`restaurant_print.rs`, Runde 157), Dialoge jetzt in `Order::Foreground` statt hinter dem Modulfenster;
echte TSE bleibt bewusste Abweichung (§4)
- [x] Handbuch: Aufbau der Vorlage, Scrollen im Fenster (Runde 117), alle Tabs inklusive
„Community“ mit echten Browser-Links (Runde 123) und in Runde 124 die Inhalte selbst — 20 Kapitel
mit 60 Blöcken aus `DocumentationApp.tsx`, zehn Modulkarten der Übersicht und 277 Versionen aus
`version.ts`/`versionArchive.ts` (die Vorlage liest sie ebenfalls statisch). Offen bleibt nur der
echte Browserstart, der sich nicht im Test prüfen lässt — `crates/ui/src/documentation.rs`,
`documentation_content.rs`, `documentation_releases.rs`, `crates/ui/src/link.rs`, Szenen
`documentation`, `documentation-overview`, `documentation-releases`, `documentation-community`
- [x] Fenster, Formulare, Kacheln (Runde 117): Fensterschatten neutral statt Akzentfarbe,
Beispieltexte in Formularen grau, keine leeren Emoji-Kästchen in Kasse, Artikeln und Schnellkasse,
Schnellkasse-Statistik in zwei Reihen zu drei
- [x] Fokusring nur bei Tastaturbedienung (Runde 116): nach einem Mausklick malte `focus_ring` einen
zweiten Rahmen um Auswahlknöpfe, die ihren Zustand schon selbst zeigen (Setup-Segmente,
Farbfelder, Währungschips, Sprachzeilen, Tabs); jetzt versteckt `FocusState.pointer` den Ring
(`crates/ui/src/focus.rs`)
- [x] POS: Produktkacheln, Barcode-Schnellerfassung, Warenkorb mit Rabatt, Bezahlabschluss, Z-Bericht mit Text-Export (Bondrucker/Zahlungsterminal gibt es in der Vorlage nicht)
- [x] Schnellkasse (Runde 154): Gerichtefotos offline (Base64, max. 2 MB, Schema v30), Bon- und Journal-PDF mit Vorschau, E-Mail-Entwurf; die TSE-Signatur bleibt eine deterministische Prüfsumme (keine Hardware, §4)
- [x] Projekte: Aufgaben-Übergänge (ein Schritt je Klick, Sprünge abgelehnt), CSV-Export nach dem GoBD-Aufbau der Vorlage und Rechnungsnummern aus der Referenzserie `INV/YYYY/NNNN` mit `BEGIN IMMEDIATE`-Vergabe (Runde 126)
- [x] App Store, Support, Editor/Textwerk: Workflows durch Tests belegt (App Store Filter/Anheften, Support Tickets/Zeiten/Rechnung/Mobile-Import/Work Items, Editor/Textwerk Speichern/Export); echte Companion-Hardware ist nicht Teil der Vorlage (§4)
- [x] Feedback (Discord) (Runde 161): Bereich „Feedback & Bugs“ mit drei Reitern, Formular, Offline-Warteschlange
und automatischem Versand, Forenbeitrag über Webhook (`thread_name` + `applied_tags`), Antworten über
`thread_id`, Thread-Ansicht mit Antwortfeld (`crates/ui/src/feedback.rs`, `crates/ui/src/feedback_native.rs`,
`crates/web/src/feedback_host.rs`; Belege `r161-*`); Webhook-Adressen nur aus Umgebungsvariablen/CI-Secrets,
Thread-Lesen optional über Bot-Token (§4)
- [x] Alle machbaren Teil-Punkte sind geschlossen; offen bleiben nur TSE-Hardware und Handprüfungen am nativen Fenster
(siehe `TODO.md`)
- [x] Rechnungen: Status-Filterchips mit Zählern und Rechnung duplizieren (Detailansicht; die Vorlage
      setzt das Symbol in jede Listenzeile) — `crates/ui/src/invoices.rs`, Beleg `rust-51`
- [x] Produkte: Kategorie-/Knapp-Filterchips mit Zählern, Produkt duplizieren und Link-Extraktor
      (Core `crates/core/src/product_link.rs`, UI `crates/ui/src/products.rs`), Beleg `rust-52`
- [x] Ersteinrichtung: System-Theme im Web-Host (`prefers_dark`, `set_theme_mode`, Start im
      System-Theme), Pflichtfeld-Hinweis in jedem Schritt, Offline-Hinweis auf dem Kontoschritt,
      Bezeichner wie in der Vorlage (UI `crates/ui/src/auth_screens.rs`), Beleg `rust-53`
- [x] **Einkauf** ist im Browser belegt: Seed-Abbild, Beleg-Vorschau, PDF-Download und `mailto`-Entwurf
      laufen live (`docs/artifacts/gui-parity/purchase-sheet-60-side-by-side.png`). **Einkauf** ist portiert (`crates/ui/src/purchases.rs`, `purchase_sheet.rs`): Duplizieren, Bestell-KPIs, DIN-A4-Belegdruck und E-Mail-Entwurf; der Browser-Druckdialog der Vorlage ist durch die PDF-Datei ersetzt; „Nachbestellen (Amazon)“ meldet bewusst, dass kein Drittanbieter-Kanal verbunden ist
- [x] **Kalender & Termine** sind portiert (`crates/ui/src/appointments.rs`, Schema v23, Beleg `rust-49`); mobiler Schnell-Anlegen-Knopf mit Bottom-Sheet (Runde 150) und Druck als PDF mit Vorschau (Runde 154) sind fertig (Drittanbieter-Sync bewusst nicht geplant, Runde 152)
- [x] **Tabellenkalkulation `table`** ist portiert (`crates/ui/src/table.rs`, Schema v22, Beleg `rust-48`); offen bleibt nur der in der Vorlage ungenutzte Vorlagen-Speicher

### Übergreifend

- [ ] Bildpaare (TS/Rust) für alle Module außer den fünf abgenommenen Ansichten
- [ ] Side-by-side-Abnahme auf Windows und macOS (bisher Linux/Xvfb)
- [ ] CI-Lauf auf dem aktuellen Stand (lokal sind fmt, clippy und Tests grün)

## 4. Bewusste Abweichungen und technische Grenzen

| Thema | Abweichung | Grund |
|---|---|---|
| Taskbar-Blur | 84 % transluzente Fläche statt Backdrop-Blur | egui 0.27 kann nicht in eine Textur rendern; ein echter Blur bräuchte einen eigenen wgpu-Pass |
| OS-Tray/Autostart | kein Tray-Symbol und keine Autostart-Verknüpfung in der nativen Shell | die Vorlage ist eine Browser-App ohne Tray; die native Shell bleibt schlank |
| Studio-Reiter | die Schublade hat Briefkopf, Daten (Zählwerte, Clean Mode, Beispieldaten) und Layout; Design und Buchhaltung liegen in den Einstellungen | die Vorlage doppelt Theme-/Währungseinstellungen im Studio; Rust hält sie an einem Ort |
| Monitor-Layout | nur Erkennung und Vorschau, kein Schreiben von Auflösung/Ausrichtung/Primärmonitor | die Vorlage hat ebenfalls keine Funktion zum Schreiben eines Layouts |
| Feedback (Discord) | Nativ Bot-Primärweg: Forenbeitrag mit Tag über `POST /channels/{channel_id}/threads`, Antwort über `POST /channels/{thread_id}/messages`, Zurücklesen von Thread-ID, `applied_tags`, Kanal-Tags (`available_tags`) und Nachrichten (eigen/fremd) über den Bot; ohne `SOCDOF_DISCORD_BOT_TOKEN` (CI: `DISCORD_BOT_TOKEN`) Webhook-Rückfall mit Hinweis. Web-Bundle ohne Bot-Token (Webhooks als Rückfall, keine Tags/fremden Antworten im Browser) | Discord-Webhooks haben keinen Lese-Endpunkt; im Browser ist der Bot-Token bewusst nicht verfügbar (wasm ist öffentlich) |
| Mobile Companion | Import über JSON/QR-Nutzlast, keine Gerätekopplung | die Vorlage kennt nur den JSON-Import; echte Hardware ist nicht Teil der Referenz |
| TSE-Signatur | deterministische Prüfsumme statt Hardware-Signatur | keine TSE-Hardware und kein Netzwerk-Backend (offline-first) |
| Restaurant-Bon/TSE | kein Bondrucker und keine TSE-Hardware | wie POS: Beleg liegt als PDF vor, Zahlarten werden erfasst |
| Audio | keine Wiedergabe, `Probehören` deaktiviert + Hinweis; kein Sound-Katalog | der Workspace hat kein Audio-Backend und keine Audio-Abhängigkeit |
| Lautstärke | `u8`-Prozent statt `f64` | `Preferences` ist `Eq`; die Referenz speichert ebenfalls Prozentwerte |
| Nachtlicht | Tint über dem eigenen Fenster | keine OS-Farbtemperatur-API ohne Plattform-Abhängigkeit |
| Anzeige | nur Erkennung und Layout-Vorschau | sicheres Schreiben von Auflösung/Ausrichtung ist plattformspezifisch |
| Persistenz | SQLite je Benutzer statt `localStorage` | die native Edition hat eine echte Datenbank; Werte und Defaults entsprechen der Vorlage |
| POS-Bondruck | kein Bondrucker | in der Vorlage nicht vorhanden; der Beleg liegt als PDF vor |
| POS-Zahlungsterminal | Karte/NFC werden nur als Zahlart erfasst | kein Terminal- oder Netzwerk-Backend, die Vorlage hat ebenfalls keins |
| POS-Z-Bericht | Rust-Erweiterung mit `.txt`-Export | die Vorlage hat keinen Z-Bericht; `window.print()` hat kein Desktop-Pendant |
| POS-Rechnung | Rechnung nur bei gewähltem Kunden | die Vorlage fällt auf Kontakt 1 zurück; Rust legt sonst nur den Beleg an |
| Produktbild | kein Upload in die Cloud; lokale Datei als Base64-Daten-URL in `products.image_url` (max. 2 MB), Emoji bleibt Fallback | die Vorlage speichert `image_url` als Base64; Rust speichert die lokale Bilddatei genauso in SQLite (Schema v29, Runde 152) |
| Produkt-SKU beim Link-Import | deterministisch aus der URL | die Vorlage würfelt (`Math.random`); Rust will reproduzierbare Importe und stabile Tests |
| Produktfilter `inaktiv`/`ausgeschlossen` | nicht als Chip vorhanden | die Vorlage wertet die Zustände aus, setzt aber nirgends eine Schaltfläche dafür |
| Ersteinrichtungs-Karte | inhaltsgesteuerte Höhe: der Kartenkörper wird vor dem Zeichnen offscreen gemessen, die Karte wächst und schrumpft mit ihm (Deckel `screen_height - 48`) | die Vorlage scrollt die Seite (`max-h-[calc(100vh-3rem)]`), Rust scrollt nur den Körper und hält Kopf- und Fußzeile im Rahmen |
| Ersteinrichtungs-Pixel | Sprachkarte hell 91,8 %, dunkel 92,9 % der Pixel ≤ 24/255 (Mittel 10,4 bzw. 11,0) | Rest ist Schrift-Rasterung (Chromium vs. egui) und der Seitenverlauf; Geometrie sitzt auf ±1 px |
| Wizard-Kartenhöhe | inhaltsgesteuert statt 610 px fest; gemessen 1280×800 (Deutsch): Sprache 448×608 gegen 448×610, Willkommen 512×347 gegen 512×348, Konto gedeckelt 752 gegen 752, Darstellung 512×649 gegen 512×648, Apps 512×752 gegen 512×752; Konto bei 1600 ausgefüllt 1121 gegen 1121 | Keine Höhendifferenz mehr außerhalb ±1 px |
| Folgezustand nach dem Anlegen | Anmeldung mit „ACCOUNT CREATED“-Toast, Konto vorausgewählt, danach Passwort → Desktop | die Vorlage zeigt denselben Bildschirm (`LoginScreen` mit `initialSuccessMessage`); Rust löste den Sperrbildschirm nicht aus, sondern öffnete direkt den Desktop – jetzt behoben |

## 5. Selbst prüfen

```bash
source "$HOME/.cargo/env"
cargo fmt -p socdof-ui -p socdof-core -- --check
cargo clippy -p socdof-ui -p socdof-core --all-targets -- -D warnings
cargo test -p socdof-core
cargo test -p socdof-ui          # enthält den Telefon-Sweep über alle Bildschirme
```

Szenen einzeln rendern (Belege erzeugen):

```bash
cargo build -q -p socdof-ui --bin socdof-ui-preview
SOCDOF_PREVIEW_OUT=target/ui-audio ./target/debug/socdof-ui-preview settings-audio
```

Die Szene wird als `light-de-settings-audio.png` und `dark-de-settings-audio.png` geschrieben;
der Filter ist ein Substring der Szenen-ID.

## 6. Zahlen

- 14 Einstellungs-Sektionen, 20 Launcher-Module (vollständig, `table` ist neu)
- 4.071 i18n-Keys je Sprache (de/en/fr/es), `catalogue-keys.json` generiert
- `cargo test -p socdof-core --lib`: 446 Tests, 0 Fehler
- `cargo test -p socdof-ui --lib`: 660 Tests, 0 Fehler (Runde 190, inkl. `empty_stock_states_offer_an_action`); `cargo test -p socdof-ui --test visual`: 2/2 grün, Golden-Snapshots in Runde 188 neu erzeugt, in Runde 189 unverändert (im Gate);
  `--test taskbar_menu`: 6/6
- Telefon-Sweep: 1.464 Fälle (360/390/412/432 px × Light/Dark) ohne Überlauf
- `cargo fmt --check` und `cargo clippy --all-targets -D warnings` sauber (2026-11-28)
- Belege: `docs/artifacts/gui-parity/rust-01`…`rust-54`
- Verbindliche Modulübersicht für alle KIs: [`feature-status.md`](feature-status.md)

## Produkte: Filterchips, Duplizieren und Link-Import (2026-11-28)

Portiert aus `SOCDOF - TS/src/components/sales/ProductsModule.tsx` und
`SOCDOF - TS/src/lib/productLinkExtractor.ts`.

- **UI** `crates/ui/src/products.rs`: Kategorie-Chips aus den geladenen Produkten (erste Sichtung,
  leere Kategorie als lokalisierte Gruppe „Allgemein“) plus Chip „Knappe Bestände“ mit Zähler;
  Suche und Chip kombinieren, ein leerer Filter zeigt `products_filter_hint`.
- **Duplizieren**: `ProductsState::duplicate_selected` legt eine Kopie mit neuer Id, Suffix
  `products_copy_name_suffix` im Namen, `<SKU>-COPY`, Bestand 0 und den übrigen Feldern des
  Originals an; Knopf in der Detailansicht, Bestätigung `products_duplicated`.
- **Link-Extraktor** `crates/core/src/product_link.rs`: `extract_amazon_asin` (blanke ASIN, `/dp/`,
  `/gp/product/`, `/gp/aw/d/`, `/d/`, `/exec/obidos/ASIN/`, `?asin=`) und
  `extract_product_from_url` für Amazon (auch regionale Domains), OTTO, MediaMarkt, Saturn, Digitec,
  Galaxus, Geizhals, Idealo, eBay (Artikelnummer) und beliebige Shops; Namen kommen aus dem
  URL-Slug (Prozent-Dekodierung, `-`/`_` als Leerzeichen), SKUs sind deterministisch aus der URL.
- **Formular**: Feld `products_link_label` + Knopf `products_link_button` füllen Name, SKU (nur wenn
  leer oder `PRD-`), Kategorie (lokalisiert je Marktplatz), ASIN, Web-Link, Shop und — bei leerer
  Beschreibung — „Importiert von …“; das neue Feld `products_description` macht die Notiz sichtbar
  und speicherbar. Unbekannte Eingaben lassen alles unverändert und melden `products_link_invalid`.
- **Suche**: `crates/core/src/store/products.rs` findet jetzt auch ASIN und Shop-Domain.
- **Verdrahtung**: 25 i18n-Keys in de/en/fr/es (Katalog **2.782**), Vorschau-Szene `products-link`,
  Sweep-Fall `products filter`; Belege `rust-52-products-{light,dark}.png` und
  `rust-52-products-link-{light,dark}.png`.
- **Verifikation**: `cargo fmt -p socdof-core -p socdof-ui -- --check`, clippy core+ui
  `-D warnings`, Core **446**, UI **476** (drei neue Tests: Filter, Duplizieren, Link-Import),
  Visual 2, Backoffice 4, Telefon-Sweep **1.464** Fälle grün.
- **Bewusste Unterschiede** (Produktbild ist seit Runde 152 als lokale Base64-Datei umgesetzt): SKU-Nummern des
  Imports deterministisch statt zufällig; die Filter `inaktiv`/`ausgeschlossen` der Vorlage haben
  dort keine Schaltfläche und sind deshalb nicht als Chip portiert.

## Rechnungen: Filterchips und Duplizieren (2026-11-28)

Portiert aus `SOCDOF - TS/src/components/sales/InvoicesModule.tsx` (Filter-Tabs und
`handleDuplicateInvoice`).

- **UI** `crates/ui/src/invoices.rs`: sechs Status-Chips mit Zählern über der Liste (`Alle`,
  `Entwurf`, `Offen`, `Bezahlt`, `Überfällig`, `Storniert` als `invoices_filter_*`); der Filter
  wirkt auf die geladene Liste, die Suche bleibt kombinierbar. Ein Filter ohne Treffer zeigt den
  Hinweis `invoices_filter_hint` statt des leeren Katalogs.
- **Duplizieren**: `InvoicesState::duplicate` kopiert Kunde, Notiz und Positionen und setzt neue Id,
  nächste freie Nummer aus dem gesamten Journal, heutiges Datum, 14 Tage Frist und den Status
  `Entwurf`; `duplicate_selected` ist der Knopf der Detailansicht und meldet `invoices_duplicated`.
  Speicher- und Validierungsfehler gehen über die vorhandenen `invoices_error_*`-Schlüssel.
- **Verdrahtung**: 9 i18n-Keys in de/en/fr/es (Katalog **2.757**), neuer Sweep-Fall `invoices filter`
  (leerer Filter auf Telefonbreite), Belege `rust-51-invoices-{light,dark}.png` (Vorschau-Szene
  `invoices`, deutsche Liste mit Chips).
- **Verifikation**: `cargo fmt -p socdof-ui -- --check`, clippy ui `-D warnings`, Core 440, UI
  **473** (zwei neue Tests: `filters_the_list_by_status_through_the_chips`,
  `duplicates_an_invoice_as_a_fresh_draft`), Visual 2 (Goldens neu erzeugt), Backoffice 4,
  Telefon-Sweep **1.456** Fälle grün.
- **Unterschied zur Vorlage**: die Vorlage hat drei Status und ein Duplizieren-Symbol je Zeile;
  Rust kennt fünf Status (Chips) und bietet die Aktion in der Detailansicht an — dieselbe
  Datenbankwirkung, ein Klick mehr.

## POS/Kasse (2026-11-27)

Portiert aus `SOCDOF - TS/src/components/sales/POSModule.tsx` und `PaymentModal.tsx`. Die Vorlage
ist eine Kassenansicht (Katalog, Warenkorb, Zahlung), kein Belegformular; Liste, Detail und Formular
bleiben zusätzlich erhalten.

- **Domäne** `crates/core/src/domain/pos.rs`: `PosOrder::discount_bp` (Basispunkte, validiert
  0…10.000) rabattiert Netto und Steuer jeder Position; `net_for`/`tax_for`/`discount_amount`;
  `PosZReport` + `z_report` aggregieren Belege, Zahlarten, Gegeben/Rückgeld und Steuergruppen.
- **Store** `crates/core/src/store/pos_orders.rs` + Schema **v24**
  (`pos_orders.discount_bp INTEGER NOT NULL DEFAULT 0`); `Store::pos_checkout` bucht Beleg,
  Lagerbewegungen und optionale bezahlte Rechnung atomar.
- **UI** `crates/ui/src/pos.rs`: neue Standardansicht **Kasse** mit Produktkacheln, Kategorie-Chips,
  Suche, Barcode-/SKU-Feld (Enter), Warenkorb mit +/−/Entfernen und Rabatt, Kundenwahl, sechs
  Zahlarten mit Schnellbeträgen und Rückgeld, Checkout, letztem Beleg sowie **Z-Bericht** mit
  Zahlarten-/Steuergruppen und Text-Export über den Systemdialog.
- **Verdrahtung**: Seed mit Kategorie, Barcode und Emoji für beide Beispielprodukte; Vorschau-Szenen
  `pos-cart`, `pos-receipt`, `pos-zreport`; 42 i18n-Keys in de/en/fr/es plus zwei Pluralpaare
  (Katalog **2.748**); der Telefon-Sweep deckt Kasse und Z-Bericht ab.
- **Bewusste Abweichungen**: kein Bondrucker und kein echtes Karten-/NFC-Terminal (die Zahlarten
  werden nur erfasst; beides gibt es in der Vorlage nicht); der Z-Bericht ist eine Rust-Erweiterung
  ohne TS-Pendant und ersetzt `window.print()` durch einen `.txt`-Export; eine Rechnung entsteht nur
  bei gewähltem Kunden (die Vorlage nutzt Fallback-Kontakt 1); der POS-Screen hat noch keinen
  Pixel-Vergleich, Maßstab ist die Funktionsparität.
- **Verifikation**: `cargo fmt --all -- --check`, clippy core+ui `-D warnings`, Core **440**, UI
  **471**, Visual 2, Backoffice 4, Telefon-Sweep **1.448** Fälle grün.
- **Belege**: `docs/artifacts/gui-parity/rust-50-pos-register-{light,dark}.png`,
  `rust-50-pos-cart-{light,dark}.png`, `rust-50-pos-checkout-{light,dark}.png`,
  `rust-50-pos-zreport-{light,dark}.png`.

**Offen:** Bondrucker, echtes Zahlungsterminal, Pixelvergleich des POS-Screens.

## Tabellenkalkulation `table` (2026-11-27)

Portiert aus `SOCDOF - TS/src/components/sales/TableModule.tsx`. Die Vorlage ist eine
Tabellenkalkulation (kein Tischplan); Tisch-Lebenszyklus, Reservierung und Storno leben weiterhin in
`restaurant` und `ios_billing`.

- **Domäne** `crates/core/src/domain/spreadsheet.rs`: Raster 8–26 Spalten (A–Z) × 20–200 Zeilen,
  `CellStyle` (fett/kursiv/unterstrichen, Ausrichtung, Schrift-/Füllfarbe, Schriftfamilie), eigener
  Formelparser für `=`, A1-Referenzen, Bereiche und `SUMME`/`MITTELWERT`/`MAX`/`MIN`/`ANZAHL`,
  Zyklusschutz (Zyklus liest 0), `#FEHLER` wie die Vorlage, Zahlen mit Komma, CSV mit Semikolon,
  BOM beim Export, Kürzung auf Maximalgröße beim Import.
- **Store** `crates/core/src/store/spreadsheet.rs` + Schema **v22** (`table_documents`): Die Vorlage
  hält Tabellen nur im React-State; Rust speichert Name, Raster, Stile, Gitternetz-/Formelbalken-
  Schalter und Zeitstempel dauerhaft (Projektregel „keine Mock-Daten“).
- **UI** `crates/ui/src/table.rs`: Ribbon Datei/Start/Einfügen/Ansicht, Formelbalken, Spaltenköpfe
  A–Z, Statuszeile (aktive Zelle, gefüllte Zellen, Hinweis), Tastaturnavigation, CSV über Pfadfeld.
- **Verdrahtung**: `AppModule::Spreadsheet` (`"table"`, 20 Module), App-Store-Eintrag (startet wie in
  der Vorlage deaktiviert), Chrome-Tile, Desktop-Icon, natives Fenster, Settings-Label, Rollenmatrix,
  71 neue i18n-Keys in de/en/fr/es (Katalog 2.678).
- **Bewusste Abweichungen**: Persistenz (die Vorlage hat keine); Bereichsfunktion über einem Block,
  der in Zeile 1 beginnt, wird mit Hinweis abgelehnt statt eine selbstreferenzierende Formel zu
  schreiben; mehrzeilige CSV-Felder werden beim Import wie in der Vorlage zeilenweise getrennt.
- **Verifikation**: `cargo fmt --all -- --check`, clippy core+ui `-D warnings`, Core 434, UI 464,
  Visual 2, Backoffice 4, Telefon-Sweep 1.424 Fälle grün; Beleg
  `docs/artifacts/gui-parity/rust-48-spreadsheet-{light,dark}.png`.

## Kalender & Termine (2026-11-27)

Die Vorlage verteilt den Kalender auf `CalendarModule.tsx` (Ansichten, Filter, Formulare) und
`lib/googleCalendar.ts` (vereinigte Ereignisliste und `.ics`-Export). Portiert ist der lokale Teil
(vereinigte Ereignisliste und `.ics`-Export); Drittanbieter-Sync ist bewusst nicht geplant (Runde 152).

- **Domäne** `crates/core/src/domain/appointment.rs`: `AppointmentCategory` (Rechnung, Kunde,
  Meeting, Frist, Privat, Allgemein), `Appointment::all_day`, `day_count`, iCalendar-Export mit
  `DTSTART;VALUE=DATE`/`DTEND;VALUE=DATE` und `CATEGORIES` für Ganztagstermine, `InvoiceEvent` +
  `invoice_events` für fällige, nicht stornierte Rechnungen (Bezahlt/Überfällig wird aus Status und
  Fälligkeit abgeleitet).
- **Store** `crates/core/src/store/appointments.rs` + Schema **v23**: `category` und `all_day` mit
  Defaults, Kategorie/Flag in Insert, Update und Mapping.
- **UI** `crates/ui/src/appointments.rs`: vierte Ansicht **Arbeitswoche** (Mo–Fr), mehrtägige und
  Ganztagstermine (eigene Leiste über den Spalten, „Ganztägig“ in Liste und Detail), Kategorie-
  Farbpunkte, Filterchips je Kategorie und „Nur Rechnungen“, Rechnungstermine als schreibgeschützte
  Einträge mit Rechnungsnummer und Status, Duplizieren (auch von Rechnungsterminen), Schnelldauern
  15 m/30 m/45 m/1 h/2 h/Ganztägig, Enddatum und Endzeit statt Dauer, Suche über Titel, Notizen und
  Rechnungsnummern. Der ICS-Export schreibt die gefilterte Liste inklusive Rechnungsterminen.
- **Verdrahtung**: keine neues Modul nötig (Kalender war bereits als 8. Modul verdrahtet);
  Vorschau-Szene `calendar-workweek`, Kalender-Fixtures mit Kategorien und einem Ganztagstermin,
  App-Demo-Seed ebenso. 23 neue i18n-Keys in de/en/fr/es (Katalog **2.701**).
- **Bewusste Abweichungen**: Drittanbieter-Kalender-Sync (OAuth, fremde API, Push der Rechnungen)
  ist bewusst nicht geplant (Runde 152) – der Rust-Kalender arbeitet ausschließlich auf der lokalen
  Datenbank; `window.print()` der Vorlage
  hat kein Desktop-Pendant, der `.ics`-Export deckt den Austausch ab; die mobilen Bottom-Sheets
  ersetzen die gestapelten Formulare der Telefonbreite. Wiederholungen und `.ics`-Import gibt es in
  der Vorlage nicht und daher auch nicht in Rust.
- **Verifikation**: `cargo fmt --all -- --check`, clippy core+ui `-D warnings`, Core **437**, UI
  **467**, Visual 2, Backoffice 4, Telefon-Sweep **1.432** Fälle grün. Der Sweep fand zwei echte
  Überläufe: ein zu breites Suchfeld in der Werkzeugleiste (jetzt eigene Zeile) und lange
  Rechnungstitel in der Agenda (jetzt mit Ellipse gekürzt); beide sind behoben.
- **Belege**: `docs/artifacts/gui-parity/rust-49-calendar-{light,dark}.png`,
  `rust-49-calendar-workweek-{light,dark}.png`, `rust-49-calendar-form-{light,dark}.png`.

**Offen:** Drucken, mobile Sheets (Drittanbieter-Sync bewusst nicht geplant, Runde 152); Pixelvergleich (dieser Block prüft Funktion).

## Ersteinrichtung: System-Theme und Abgleich mit der Vorlage (2026-11-28)

Vorlage: `SOCDOF - TS/src/components/auth/AuthGate.tsx` (Setup-Wizard, `setupTheme`,
`auth.offlineNotice`) und `LanguageSelectionModal` (Sprachkarte).

- **System-Theme im Web-Host** (`crates/web/src/lib.rs`): `ThemeMode::System` wird über
  `window.matchMedia("(prefers-color-scheme: dark)")` aufgelöst (`prefers_dark`). Der Host startet mit
  `ThemeMode::System` statt fest dunkel, liest die Browser-Vorliebe im Sekundentakt neu
  (`last_theme_check`, nur bei aktivem `System`) und zeichnet bei einem Wechsel sofort neu.
  `set_theme_mode` ist die einzige Stelle, die gespeicherte Einstellung, Wizard-Wahl und
  Taskbar-Umschalter auf `Appearance` abbildet; die Wizard-Wahl wird als Benutzervorliebe gespeichert.
  `web-sys` bekommt dafür das Feature `MediaQueryList`.
- **Wizard** (`crates/ui/src/auth_screens.rs`): `* Pflichtfelder` steht wie in der Vorlage in jedem
  Schritt (vorher nur auf dem Kontoschritt), und der Kontoschritt zeigt die gelbe
  `setup_offline_notice`-Karte über der Sicherheitsfrage.
- **Texte** (`crates/ui/locales/{de,en,fr,es}.json`): „Passwort bestätigen“, „Sicherheitsfrage zur
  Wiederherstellung (optional)“, „Recovery answer“, der Standard-Avatar-Hinweis und der Untertitel der
  Sprachkarte („… for the SOCDOF Desktop Suite …“) folgen wieder der Vorlage; neuer Key
  `setup_offline_notice`, Katalog **2.783** Keys.
- **Verifikation**: `cargo fmt --all`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
  `cargo test -p socdof-ui --lib` (**476**), `cd crates/web && trunk build --release` grün. Im Browser
  (1280×800) rendert der Rust-Host bei heller Browser-Vorliebe hell und bei dunkler dunkel; die
  Wizard-Schritte zeigen Hinweis und Offline-Karte in beiden Erscheinungen.
- **Pixelabgleich der Sprachkarte** (TS-Screenshot 1792×1812, Rust 1280×800, beide auf die Kartenbox
  beschnitten und auf 446×608 normalisiert): identische Kartenbox 446×608, mittlere absolute
  Abweichung **16,4/255**, **88,7 %** der Pixel innerhalb 24/255. Der Rest ist Schrift-Rasterung
  (Chromium vs. egui) und ein 2–4 px vertikaler Versatz der Zeilen.
- Belege: `docs/artifacts/gui-parity/rust-53-setup-language-{light,dark}.png`,
  `rust-53-setup-language-compare.png` (TS links, Rust rechts),
  `rust-53-setup-account-{light,dark}.png`.

## Wizard-Schrittfolge und Kacheln auf Referenzstand (2026-11-28)

- **Schrittfolge**: Die Vorlage hat fünf Wizard-Schritte und keinen Prüfschritt; `auth.create` legt
  direkt an und endet auf dem Anmeldebildschirm. Rust führt jetzt dieselben fünf Schritte
  (`SETUP_STEPS = 5`), der letzte Schritt legt mit „Konto erstellen" an.
- **Apps**: `SETUP_MODULE_TILES` folgt `SETUP_MODULE_OPTIONS` inklusive `stock` („Lager"), die
  Modulzeile ist 70 px hoch mit Icon links, Titel/Beschreibung rechts und Häkchen oben rechts
  (84 px bei zweizeiliger Beschreibung), die Vorlagenkarte 94 px. Persönliches Konto: 2 Vorlagen und
  8 Modulzeilen wie die Vorlage.
- **Konto**: Passwortfelder 44 px, „Antwort *"-Label wie die Vorlage, Hinweis 104 px,
  Sicherheitsfrage-Block mit 8-px-Abständen, Passwort-Tipps zweizeilig.
- **Gemessen (Renderer-Messung, 1280×800, Deutsch)**: Sprache 448×608 / TS 448×610 ·
  Willkommen 512×347 / 512×348 · Konto gedeckelt 752 / 752 · Darstellung 512×649 / 512×648 ·
  Konto ungedeckelt bei 1600 ausgefüllt 1121 / 1121.
- **Offen**: keine Kartenhöhe mehr außerhalb ±1 px; die Apps-Kacheln sind implementiert, aber noch
  nicht neu fotografiert (`rust-57-*` enthält Sprache, Willkommen und Konto).
- **Technische Grenze**: Am 432-px-Fenster scrollt der Kontoschritt unter dem Body-Clip; die Zeilen
  unterhalb sind geclippt und unsichtbar, der Test `the_error_band_stays_clear_of_the_form_rows_on_a_phone`
  bewertet deshalb nur die sichtbaren Zeilen.
- **Live geprüft (2026-11-29, ausgeliefertes `/rust/`, 1280×800, hell)**: Willkommen-Karte
  227..572 im Screenshot (347–348 px gegen 348 der Vorlage), Sprachkarte unverändert 448×610.
- **Belege**: `docs/artifacts/gui-parity/rust-57-{language,welcome,account}-800.png`,
  `rust-57-account-1600(-filled).png`, `rust-57-ts-apps-800.png` (Referenz-Kachelraster),
  `rust-58-{language,welcome}-800.png` (live, hell).

## Startmenü und Taskbar links (2026-11-29)

Das Startmenü ist jetzt die Referenzkarte: 384 Punkte breit bei `left-4`, 20 Punkte Polster,
Firmenkopf mit 36-Punkte-Marke, Suche, „ANGEHEFTETE APPS" mit „Alle Apps (8)", 4×2-Kachelraster in
der Reihenfolge der Vorlage (Einstellungen, Dashboard, App Store, Handbuch / Kontakte, Kalender,
Taschenrechner, Widgets), Fußzeile mit Konto und den Scheiben für Vollbild, Design und Energie
(öffnet den vorhandenen Flyout mit Sperren / Abmelden / Beenden). „Alle Apps" öffnet die
Befehlspalette.

Taskbar links: Suchpille vor der Task-Ansicht, 106 Punkte breit, danach die Task-Ansicht und
angeheftete Apps. Angeheftet waren zu diesem Zeitpunkt vier (Dashboard, Kontakte, Kalender,
Einstellungen); die Vorlage pinnt sechs (Dashboard, Rechnungen, Abrechnung, Kontakte, Kalender,
Einstellungen) - nachgezogen am 2026-11-30, siehe Abschnitt oben.

Gemessen (hell, hover-freie Referenz, Band `y = h-96 .. h-6`): Taskbar gesamt 13,29 → **12,46**,
Suchpille + Task-Ansicht (x 110–400) 19,41 → **17,16**, angeheftete Apps (x 400–760) 16,44 →
**14,33**, Tray 12,16 → 12,09. Startmenüfläche über der Referenzkarte: Mittel 27,35, 23,6 %
identische Pixel.

In Runde 179 erledigt: die Karte „SOCDOF Desktop herunterladen" und die Chip-Reihe
DE / Handbuch / GitHub / Feedback sind umgesetzt und im Browser belegt (Belege `r179-*`,
`r179-browser-proof.md`); die früheren Belege `start-menu-67-*`, `taskbar-67-before-after.png`,
`desktop-67-*-light.png`.

## Desktop-Kacheln aus der Vorlagenliste, Taskbar-Zeile und Pillen neu gemessen (2026-11-30)

- **Kachelsatz**: Der Desktop füllt das Raster jetzt aus `SETUP_CORE_MODULES` plus gewählter Vorlage
  (`AuthGate.tsx:173-183`), spaltenweise sechs Zeilen (`resolveAllDesktopPositions`) – zwölf Apps für
  Geschäftskonten, elf für private. „Lager" ist ein eigener Desktop-Slug und öffnet das vorhandene
  Produkt-Journal (`ProductsView::Journal`), kein eigenes Modul; neues `Icon::Layers` aus dem
  lucide-Pfad. Der Kontotyp wird beim Auto-Login/Login wieder aus dem Store gelesen
  (`stored_account_type`), vorher startete jeder Desktop als „personal".
- **Taskbar**: sechs Pins wie die Vorlage (Dashboard, Rechnungen, Abrechnung, Kontakte, Kalender,
  Einstellungen), App-Buttons 38 (Kalender 44), Suchpille exakt nach CSS (12 px `#475569` bei +38,
  14 px Icon bei +21, Fläche `#ebedf4`, Rand `#d6dfe9`), Sprachpille aus dem aktiven Locale statt fest
  „DE".
- **Deckkraft**: Die Vorschau-Pille stapelte transluzente Rechtecke; egui blendet anders als der
  Browser, dadurch war sie auf der weißen Leiste verwaschen und auf der dunklen etwa dreifach zu
  stark, mit sichtbaren senkrechten Streifen. Beide Pillen blenden jetzt selbst gegen die Leiste und
  zeichnen deckend, der Verlauf ist ein Mesh mit gemeinsamen Kanten. Gegenprobe: hell `(232,232,253)`
  gegen `(234,229,255)`, dunkel `(26,33,72)` gegen `(30,33,74)`, keine Streifen mehr.
- **Sitzhöhe**: Die Taskbar-Glyphen saßen 3,5 Punkte zu hoch (2 Punkte über der Buttonmitte); jetzt
  deckungsgleich (Kontakte-Tinte 1862–1887 in beiden Aufnahmen, Kalenderband 1 Gerätepixel daneben).
  `Icon::Receipt` folgt dem lucide-Beleg (Zickzack-Kanten und `$`), Label-Umbruch bei 88 Punkten wie
  die Vorlage („Taschenrechn/er").

| Theme | Mittel | identisch | ≤ 24/255 | Taskbar-Band (y ≥ 1826) |
|---|---|---|---|---|
| hell | **2,90** (vorher 3,34) | 7,8 % | **98,8 %** (vorher 96,8 %) | **8,25** (vorher 11,93) |
| dunkel | **3,54** (vorher 4,15) | 0,4 % | **98,8 %** (vorher 96,9 %) | **8,64** (vorher 16,00) |

Die Uhrbox (x 1560–1790, y 1830–1922) ist ausgenommen, weil die beiden Aufnahmen diesmal nicht in
derselben Sekunde entstanden; mit ihr 3,05 / 3,81. Regionen hell/dunkel: Icon-Raster 4,06 / 4,79,
Wallpaper 2,21 / 2,83, Tray-Buttons 5,40 / 5,67, Sprachpille 14,30 / 12,05, Vorschau-Pille
22,54 / 23,85. Offen: Strichstärke der handgezeichneten Icons (1,8 gegen 1,67 der Vorlage), die
Kalenderkarte ist einen halben Punkt schmaler.

Belege: `desktop-68-{side-by-side,diff,tray,region-icons}-{light,dark}.png`,
`{ts,rust}-68-desktop-{light,dark}.png`.

## Desktop live vermessen, hell und dunkel (2026-11-29)

| Theme | Mittel | identisch | ≤ 24/255 | Tray-Band |
|---|---|---|---|---|
| hell | **3,34** (vorher 3,38) | 7,3 % | **96,8 %** | 11,93 (vorher 13,81) |
| dunkel | **4,15** (vorher 4,19) | 0,3 % | **96,9 %** | 16,00 (vorher 17,66) |

Der Tray hängt jetzt an der Referenz-Uhrbox (79 Punkte Textbreite, 99 mit Polster) statt an der
eigenen Mono-Metrik; die beiden Aufnahmen eines Paares entstehen in derselben Sekunde (zwei
CDP-Sitzungen, Sekunde vor und nach dem Schuss geprüft), damit die Uhr nicht das Sekundenrennen
misst.

Regionen hell: Icons 6,76 → **3,58** · Pille 17,06 → 16,00 · Sprachpille 14,00 → 9,63 · Uhr
18,34 → **17,25**. Dunkel: Icons 7,16 → **3,93** · Pille 27,38 → 26,59 · Sprachpille 12,95 → 8,71 ·
Uhr 18,55 → **17,97**. Alle Zielwerte (Icons < 6,75/9,68, Uhr ≤ 18,03/18,27, Pillen ≤ 17,26/27,63
und ≤ 15,12/14,03) sind in beiden Themes eingehalten; im Icon-Band bleibt nur Kantenglättung der
runden Kappen. Belege `desktop-66-*`.

- Der Messlauf ist ohne Einrichtung wiederholbar: `scripts/gui-parity/seed-desktop.js` schreibt das
  Seed-Image in IndexedDB, `scripts/gui-parity/README.md` beschreibt die Schritte.
- Größter Einzelposten war der Wallpaper-Wash im dunklen Theme (19 % zu stark); im Tray bleiben Pille
  (19,3) und Uhr (23,3) die teuersten Regionen, weil Text- und Verlaufs-Rendering abweicht.
- Belege: `desktop-62-side-by-side-{light,dark}.png`, `desktop-62-diff-{light,dark}.png`,
  `desktop-62-tray-{light,dark}.png`.

## Desktop am Referenzbild gemessen (2026-11-29)

- **Desktop**: gleiche acht Standardkacheln in gleicher Reihenfolge, gleiches Raster (104 × 116, sechs
  Zeilen je Spalte), gleiche Kachel- und Labelgröße, Verlauf mit zwei Akzent-Glows statt der teal
  getönten Fläche, kein Sitzungs-Chip mehr über der Taskleiste, Uhrzeit im 12-Stunden-Format der
  Vorlage. Messung im gleichen 1792 × 1922-Bild: **4,56/255** mittlere Abweichung, **96,0 %** der
  Pixel ≤ 24/255.
- **Tray**: Web-Vorschau-Pille with pink dot and globe, language pill, speaker, theme and fullscreen
  in the reference order; the bell is gone and the labels wrap in the 86 point box. Bild-Nachweis
  steht noch aus, weil die Vorschau in die Einrichtung zurückgefallen ist; geprüft sind die Goldens.
- **Offen**: erneute Live-Messung beider Builds (auf 896 × 961 war der Vergleich zuletzt 4,56/255 mit
  96,0 % ≤ 24). Schrift: die Vorlage lädt Plus Jakarta Sans, nicht Inter — beide Editionen nutzen
  dieselbe Familie.
- Belege: `docs/artifacts/gui-parity/desktop-61-side-by-side.png`, `desktop-61-diff-x6.png`.

## Beide Editionen aus dem Repo gehostet, Einkauf auf Referenzstand (2026-11-29)

- **Hosting**: `npm install` im Wurzel-Workspace installiert beide Apps (Vite + React der Referenz),
  `scripts/preview-both-editions.sh` liefert `/` (TS) und `/rust/` (Rust) auf Port 3001 mit dem
  generierten `api/languages`. Damit sind beide Editionen wieder live vergleichbar, ohne externen
  Build.
- **Einkauf**: vier KPI-Karten (Beschaffungsvolumen, Bestellt, Eingegangen, Aktive Lieferanten) aus
  der ungefilterten Liste und „Bestellung duplizieren“ (Formular vorbelegt, Nummer und Stichtage
  neu, geschrieben wird erst beim Speichern) wie `PurchasesModule.tsx`; offen bleibt nur der
  PDF-/E-Mail-Druck der Bestellung.
- **Sprachkarte live gemessen** (1280×800, hell, beide Editionen im selben Browser): mittlere
  Abweichung **9,14/255**, **64,8 %** identisch, **92,8 %** ≤ 24/255 (vorher 10,4/255, 91,8 %);
  Belege `ts-59-language-800.png`, `rust-59-language-800.png`,
  `language-59-side-by-side.png`, `language-59-diff-x6.png`.

## Beide Editionen parallel gehostet, Sprachkarte im Pixelraster (2026-11-28)

Vorlage: `SOCDOF - TS/src/components/auth/AuthGate.tsx` (Sprachkarte) und die laufende
Referenz-Anwendung selbst (Geometrie über das DOM ausgelesen, nicht geschätzt).

- **Ein Port, beide Editionen**: `scripts/preview-both-editions.sh` baut die Rust-Edition
  (`trunk build --release`, `/`) und die TS-Referenz (`vite build`, `/ts/`) in einen Baum und liefert
  sie über `scripts/preview_server.py` aus (`no-store`, damit ein Neubau beim Reload sichtbar ist).
  Ein generiertes `api/languages` hält die Sprachpakete der Referenz am Leben – ohne diesen Endpunkt
  fällt sie auf ihre hartkodierten Katalogtexte zurück und der Vergleich misst den falschen Text.
- **Geometrie der Sprachkarte** (`crates/ui/src/auth_screens.rs`, `crates/ui/src/auth_kit.rs`):
  Zeilenabstand von egui abgeschaltet (`item_spacing.y = 0`), Untertitel als fester 44-px-Block,
  Listenband auf den festen 155-px-Kopf der Vorlage gesetzt, 10 px zwischen den Zeilen
  (`space-y-2.5`), Fußzeile 48 px mit 16 px Abstand (`mt-4 h-12`), 4 px Abstand zur Scrollleiste
  (`pr-1`). Zeilen liegen bei y = 277/355/433/511 (Vorlage 278/356/434/512), Karte 448×610 identisch.
- **Akzentwäsche**: Chips und gewählte Zeile nutzen hell das indigo-50 der Vorlage (`#eef2ff`, in
  beiden Bildern identisch gemessen) und dunkel eine `indigo-500`-Überlagerung (10 % Chip, 15 % Zeile)
  statt einer einzigen 10-%-Wäsche in beiden Erscheinungen.
- **Text**: `setup_wizard_welcome_body` folgt in de/en/fr/es wieder `auth.wizardWelcome`.
- **Verifikation**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets --
  -D warnings`, `cargo test -p socdof-ui --lib` (**476**), `trunk build --release` grün. Funktionsprobe
  in den gehosteten Builds: Deutsch wählen und Weiter führt in beiden Editionen auf Schritt 2.
- **Pixelabgleich** (1280×800, gleiche Kartenbox 416,95–864,705, ohne Skalierung): hell **10,4/255**
  mittlere Abweichung, **91,8 %** der Pixel ≤ 24/255, **64,9 %** identisch; dunkel **11,0/255**,
  **92,9 %** ≤ 24/255 (vorher 16,4/255 / 88,7 %). Rest ist Schrift-Rasterung und der Seitenverlauf.
- **Inhaltsgesteuerte Karte**: `measure_wizard_body` zeichnet den Kartenkörper vorab in einen offscreen
  Clip und misst ihn; `WIZARD_CHROME` addiert Kopf, Fußzeile und Polster. Die Karte folgt damit dem
  Inhalt (Begrüßung 512×344, Konto/Apps gedeckelt bei 752) statt fester 610 px. Die Messung läuft auf
  Klons von `AuthState`/`FocusState` (`FocusState::set_measuring`), damit die Probe den echten
  Tastaturfokus nicht abgibt – vorher verlor jedes Feld nach einem Klick die Eingabe.
- **Schrittaufbau wie die Vorlage**: das Workspace-Panel („Make your workspace yours“, Akzent-Kachel,
  Untertitel, „Überspringen“) trägt die Vorlage in **beiden** optionalen Schritten; Rust zeichnet es
  jetzt in `wizardStep 2` (Darstellung) und `3` (Apps) gleich. Der Apps-Schritt führt zusätzlich das
  Label „App-Vorlage“ (`auth.setupTemplate`) über den Vorlagenkarten, wie die Referenz.
- **App-Liste kuratiert**: der Apps-Schritt folgt nicht mehr dem Modulkatalog, sondern
  `SETUP_MODULE_TILES` in der Reihenfolge von `SETUP_MODULE_OPTIONS` (Rechnungen, Buchhaltung,
  Kontakte, Produkte, Einkäufe, Kalender, Taschenrechner, Praxis & Therapie, Support, Kasse, Widgets,
  Berichte); für ein persönliches Konto bleiben Kontakte, Produkte, Kalender, Taschenrechner,
  Praxis & Therapie, Widgets, Berichte – dieselben Kacheln und Texte wie die Vorlage. Die
  Vorlagenkarte heißt wie dort „Practice“ (de „Praxis“, fr „Cabinet“, es „Consulta“).
- **Kontoschritt**: die doppelte Passwortregel-Box entfällt (die Vorlage nennt die Regeln einmal als
  graue Zeile unter dem Stärke-Messer), Blockfolge ist Anzeigename, Benutzername, Kontotyp,
  Profilbild, Passwort, Bestätigung, Offline-Hinweis, Sicherheitsfrage, Antwort.
- **Behoben**: Passwort und Bestätigungspasswort hatten dieselbe automatische egui-Id, sobald der
  Stärke-Messer erschien; das Bestätigungsfeld war dann weder fokussierbar noch tippbar. Beide Felder
  tragen jetzt `Id::new(("socdof-field", label))` wie die übrigen Felder.
- **Folgezustand nach dem Anlegen** (`AuthState::create_first_admin`): die Vorlage ruft nach dem
  Anlegen `setCreatedNotice(...)` und fällt auf den `LoginScreen` zurück – kein Auto-Login. Rust
  setzt jetzt `AuthView::Login`, lässt `username` auf dem neuen Konto stehen, räumt `session`/`user`
  und setzt `status = auth_setup_done`, das den „ACCOUNT CREATED“-Toast zeigt; das zusätzliche grüne
  Badge unter dem Passwortfeld entfällt, weil die Vorlage nur den Toast kennt. Ein Test hält das
  fest (`first_run_creates_the_first_admin_and_signs_in_from_the_login_screen`).
- **Bedienprüfung** (Playwright gegen die gehosteten Builds): beide Editionen von der Sprachkarte
  über Willkommen, Konto, Darstellung, Apps und Abschluss bis zum Folgezustand; Rust zeigt danach
  denselben Anmeldebildschirm mit „ACCOUNT CREATED / Account created successfully! Please sign in
  with your password.“, und das Passwort aus dem Wizard öffnet den Desktop mit „Test User @admin“
  und den gewählten Apps (Kontakte, Kalender, Taschenrechner, Widgets).
- **Restabweichungen (gemessen, offen)**:
  - Darstellung: 512×649 gegen 512×648 – 1 px (geschlossen, vorher 16). Alle Blockanfänge liegen
    auf der Referenz (Kopfzeile, Akzentreihe, Moduszeile, Wandbildkasten).
  - Willkommen: 512×347 gegen 512×348 – 1 px (geschlossen, vorher 8).
  - Konto bei 1280×1600, ausgefüllt: 1121 gegen 1121 – identisch (vorher 74, dann 7). Erreicht über
    echte Blockstruktur: Passwortfelder 44 wie die Textfelder, „Antwort"-Label, Hinweis 104,
    8-px-Abstände im Sicherheitsfrage-Block, zweizeilige Passwort-Tipps, 8 px zwischen
    „Antwort"-Label und Feld. Bei 1280×800 sind beide gedeckelt (Rust 752, Vorlage 752).
  - Sprache: 448×608 gegen 448×610 – 2 px (im Raster).
- **Geschlossen in diesem Block**: die Schrittfolge (5 Schritte, kein Prüfschritt), die App-Kacheln
  (70 px Modulzeile mit Icon links und Häkchen oben rechts, 94 px Vorlagenkarte, 8 Modulzeilen
  inklusive „Lager") und die Kontohöhe (74 → 7 px). „Lager" schaltet in Rust das Produktmodul, weil
  Lagerbewegungen dort liegen; die Kachel selbst, ihr Text und ihre Beschreibung folgen der Vorlage.
- Belege: `docs/artifacts/gui-parity/rust-54-language-{light,dark}.png`,
  `rust-54-language-compare-{light,dark}.png` (TS links, Rust rechts),
  `rust-54-setup-welcome-light.png`.
- Belege Wizard-Schritte: `docs/artifacts/gui-parity/rust-55-{language,welcome,account,appearance,apps,finish}-{light,dark}.png`
  (1280×1600, ungedeckelt), `rust-55-{appearance,apps}-1280x800.png` (Deckel bei 752),
  `rust-55-created-desktop.png` sowie die Referenzbilder `ts-55-*`.

## Desktop über drei Viewports, Runde 69

Gemessen bei 1280×800, 1440×900 und 896×961, je hell und dunkel, gleicher Seed, DPR 2 und
eingefrorener Uhr (`2026-11-30T02:52:33Z`). Die Uhr ist in beiden Frames enthalten, nicht
ausgenommen.

| Viewport | Theme | Mittel | ≤ 24/255 | Taskbar-Band |
| --- | --- | --- | --- | --- |
| 1280×800 | hell | 2,38 | 98,82 % | 7,45 |
| 1280×800 | dunkel | 2,58 | 98,88 % | 7,52 |
| 1440×900 | hell | 2,04 | 99,06 % | 5,83 |
| 1440×900 | dunkel | 2,23 | 99,11 % | 5,98 |
| 896×961 | hell | 2,93 | 98,64 % | 8,21 |
| 896×961 | dunkel | 3,03 | 98,67 % | 8,57 |

- **Geschlossen**: Uhr-Datumszeile (+1,5 Punkt), Uhr-Laufweite (−0,04 Tracking gegen den
  breiteren Mono-Schnitt), Start-Logo und Taskbar-Glyphen (je 0,5 Punkt), Wandbild-Interpolation
  in OKLab mit Wash 1,05 / 0,74, Kachelgradienten in OKLab. Damit liegt das Taskbar-Band bei
  7,45–8,57 (Runde 68: 8,45–11,57) und das dunkle Mittel überall unter dem Ziel 3,54.
- **Funktionale Prüfung** (`scripts/gui-parity/desktop-functions.mjs`, Rust-Hook
  `window.wasmBindings.socdof_parity()`): zwölf Kacheln und sechs Pins werden geklickt, der
  geöffnete Screen samt gemalter Kartenüberschrift gelesen und über den Zurück-Knopf der Karte
  geschlossen; Suchpille öffnet die Befehlspalette und Escape schließt sie; die Sprachkarte
  öffnet den neuen Sprachenwähler und schaltet auf Englisch und zurück; die Referenzkacheln
  (12) und Tray-Pins (6) werden aus dem Referenz-DOM gelesen und in Reihenfolge und Text
  verglichen.
- **Dabei repariert**: Kopfkarten lagen in sieben Modulen (Dashboard, App Store, Handbuch,
  Einstellungen, Rechnungen, Projekte, Fleet, Quick Billing, Restaurant) **innerhalb** des
  Scrollbereichs und schoben sich unter die Titelleiste, wo der Zurück-Knopf nicht mehr
  erreichbar war; die Kopfkarte steht jetzt über dem Scrollbereich. Die Sprachpille der Taskbar
  war bis hierher nur gemalt und öffnet jetzt den Sprachenwähler (`LanguageSelectionModal` der
  Vorlage) mit sofortigem Sprachwechsel und gespeicherter Präferenz.
- **Offen**: `896×961` hell liegt 0,03 über dem Mittelziel und beide 896er Messungen 0,13–0,16
  Prozentpunkte unter der Pixelquote (Textkanten der Kachelunterschriften und der Uhr, deren
  Schrift rund 1,5 % breiter läuft als die Referenzschrift). Die Kartenüberschriften von
  Dashboard (`Übersicht`), Handbuch (`SOCDOF-Handbuch`), Abrechnung (`Buchhaltung`) und Einkauf
  (`Bestellungen`) sind kürzer als die langen Referenztitel; Kachelname, Ziel und Rücksprung
  stimmen. Die Kachel `Lager` öffnet weiterhin das Produktjournal (`products`), der
  Taschenrechner ein eigenes Fenster ohne Screen-Kennung.
- Belege: `docs/artifacts/gui-parity/desktop-69-*` und `docs/artifacts/gui-parity/desktop-69-metrics.md`.

## Desktop: Wandbild über den ganzen Viewport, Runde 70

Gemessen bei 1280×800, 1440×900 und 896×961, je hell und dunkel, gleicher Seed, DPR 2 und
eingefrorener Uhr (`2026-11-30T02:52:33Z`). Die Referenzaufnahmen sind gegenüber Runde 69
unverändert, neu aufgenommen wurde die Rust-Edition.

| Viewport | Theme | Mittel | ≤ 24/255 | Taskbar-Band |
| --- | --- | --- | --- | --- |
| 1280×800 | hell | 2,23 | 98,82 % | 6,72 |
| 1280×800 | dunkel | 2,07 | 98,88 % | 6,70 |
| 1440×900 | hell | 1,97 | 99,06 % | 5,72 |
| 1440×900 | dunkel | 1,84 | 99,11 % | 5,81 |
| 896×961 | hell | 2,74 | 98,64 % | 8,19 |
| 896×961 | dunkel | 2,38 | 98,67 % | 8,46 |

- **Geschlossen**: Das Wandbild deckte nur die Arbeitsfläche statt des ganzen `h-screen`-Desktops
  ab (Scheiben um ein Viertel bis ein Drittel der Taskbar-Höhe zu hoch, Streifen hinter der
  Taskbar auf Panel-Farbe); der 64-Punkt-Blur lief als Smoothstep-Band statt als Gauß
  (`½·erfc((d − r)/(σ·√2))`, σ = 64); die zweite Scheibe nahm die Basisfarbe statt
  `--accent-hover` und einen Wash-Faktor statt der Theme-Opazitäten 25/20 (hell) und 20/15
  (dunkel). Alle sechs Mittelwerte liegen jetzt im Ziel, vier Messungen auch in der Pixelquote.
- **Offen**: `896×961` bleibt 0,13–0,16 Prozentpunkte unter der Pixelquote von 98,8 % (Textkanten
  der Kachelunterschriften und der Uhr); das Taskbar-Band von `896×961` liegt mit 8,19 / 8,46 über
  dem Ziel 7,45 / 7,52. Aus Runde 69 unverändert offen: die kürzeren Kartenüberschriften von
  Dashboard, Handbuch, Abrechnung und Einkauf sowie die Kachel `Lager`, die das Produktjournal
  öffnet.
- Belege: `docs/artifacts/gui-parity/desktop-70-*` und
  `docs/artifacts/gui-parity/desktop-70-metrics.md`.

## Desktop: Referenzpalette, Tray-Geometrie und gleiches Kachelraster, Runde 71

Gemessen bei 1280×800, 1440×900 und 896×961, je hell und dunkel, gleicher Seed, DPR 2 und
eingefrorener Uhr (`2026-11-30T02:52:33Z`). In dieser Runde wurden **beide** Editionen neu
aufgenommen, weil der Referenz-Workspace neu aufgebaut wurde.

| Viewport | Theme | Mittel | ≤ 24/255 | Taskbar-Band |
| --- | --- | --- | --- | --- |
| 1280×800 | hell | 1,51 | 99,15 % | 6,31 |
| 1280×800 | dunkel | 1,52 | 99,21 % | 5,87 |
| 1440×900 | hell | 1,27 | 99,31 % | 5,37 |
| 1440×900 | dunkel | 1,34 | 99,37 % | 5,24 |
| 896×961 | hell | 1,66 | 99,02 % | 7,65 |
| 896×961 | dunkel | 1,69 | 99,06 % | 7,62 |

- **Geschlossen**: Die Kachelfarben folgten der Tailwind-v3-Palette, die Referenz läuft auf v4
  (elf Kacheln mit anderen Hex-Werten, z. B. Lager `#fd9b00 → #d08700`); die
  „Web-Vorschau“-Pille malte ihren Verlauf achsparallel und diagonal statt horizontal und von der
  Rundung beschnitten (weißer Streifen links); Sprachpille und Uhr waren 10,5 Punkte zu schmal
  angesetzt (`clock_left` war die Textbreite statt der Referenz-Buttonkante); die Fenstertitel von
  Dashboard, Abrechnung, Handbuch und Einkauf wichen ab. Zum ersten Mal liegen **alle sechs**
  Pixelquoten über 98,8 % und alle sechs Mittelwerte deutlich im Ziel.
- **Offen**: Das Taskbar-Band von 896×961 liegt mit 7,65 / 7,62 über dem Ziel 7,45 / 7,52; die
  verbliebene Differenz sitzt in den Glyphenkanten der Referenztexte und in der Karte des
  Kalender-Pins der Taskbar. In Runde 179 erledigt: die Kachel `Lager` (`stock`) öffnet ein eigenes Modul mit
  „Lagerbewegungen" statt des Produktjournals (Belege `r179-stock-*`, `r179-browser-proof.md`).
- **Geprüft**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui -p socdof-core --all-targets
  -- -D warnings`, `cargo test -p socdof-ui` (479 lib, Integrationstests 8/10/17/2/12) und
  `trunk build --release` grün; die Goldens der Desktop- und Titelszenen sind bewusst neu erzeugt.
- Belege: `docs/artifacts/gui-parity/desktop-71-*`, `ts-71-*`, `rust-71-*` und
  `docs/artifacts/gui-parity/desktop-71-metrics.md`.

## Nach der Nutzer-Durchsicht: Ring, Spaltenbreite, Beschriftung, Sperrbildschirm

- **Behoben**: Der Fokusring der Formularfelder saß nicht um das Feld, sondern um die ganze
  Widget-Fläche (über die Karte hinaus) — er folgt jetzt dem Rahmen des Feldes. Die Formularspalte
  reichte unter die Scrollleiste, wodurch die rechte Feldkante abgeschnitten war (`BODY_RAIL = 12`
  in Messung und Darstellung). Desktop-Beschriftungen brachen mitten im Wort um und schieben die
  nächste Zeile an — jetzt eine Zeile mit Auslassungspunkten. Der Sperrbildschirm hat die
  Fensterknöpfe des Anmeldebildschirms (minimieren, Vollbild, schließen, Sprache) plus
  Beenden-Rückfrage; vorher konnte man aus dem gesperrten Zustand die App nicht verlassen.
- **Geprüft**: `cargo fmt`, `clippy -p socdof-ui --all-targets -D warnings`, `cargo test -p socdof-ui
  --test wizard` (13) und `--test visual` (Goldens unverändert) grün, `trunk build --release` grün;
  Browseraufnahmen bei 896×961 hell und dunkel.
- **Offen aus derselben Durchsicht**: Anmelde-Animation vor dem Desktop, Knöpfe am unteren Rand ohne
  Wirkung, 2-Sekunden-Sperre am Desktop-X, und der App-Abgleich (zuerst Einstellungen).

## Einrichtung: Felder nehmen wieder Tastatur an (Nachtrag zu Runde 72)

- **Behoben**: Im Einrichtungsassistenten (Schritt 2, Administrator-Konto) blinkte der Cursor in
  Anzeigename, Benutzername und beiden Passwortfeldern, nahm aber kein Zeichen an. Die Höhenmessung
  des Assistenten malt den Rumpf offscreen auf eine Kopie des Formulars; die Probe-Felder hatten
  dieselben egui-IDs wie die echten und verbrauchten jedes `Event::Text` in der Wegwerfkopie. Die
  Feld-ID hängt jetzt am Messflag (`auth_kit::field_id`), damit nur die echten Felder Fokus halten.
- **Geprüft**: Playwright gegen das Release-WASM bei 896×961 in hell und dunkel — eingegebenes
  `Max Tester` steht im Feld, Fokusring und Initialen `MT` folgen, das Passwortfeld maskiert und zeigt
  die Stärke; Test `the_measuring_pass_of_the_wizard_uses_its_own_field_ids` (der Kopflauf kann das
  Verschlucken der Tastatur selbst nicht nachstellen, deshalb prüft er die getrennten ID-Familien);
  `cargo fmt`,
  `clippy` und `cargo test -p socdof-ui` grün. Belege `setup-typing-896x961-{light,dark}.png`.
- **Offen (kosmetisch)**: bei scrollendem Assistenten schneidet die Scrollleiste die rechte Feldkante
  an, und die Stärkezeile liegt auf der Feldkante.

## Desktop: Taskbar-Band geschlossen, Runde 72

Gemessen gegen die unveränderten Referenzaufnahmen aus Runde 71, Edition neu aufgenommen (DPR 2,
eingefrorene Uhr `2026-11-30T02:52:33Z`, Zeitzone `America/New_York`, gleicher Seed).

| Viewport | Theme | Mittel | ≤ 24/255 | Taskbar-Band |
| --- | --- | --- | --- | --- |
| 1280×800 | hell | 1,48 | 99,17 % | 5,84 |
| 1280×800 | dunkel | 1,50 | 99,21 % | 5,44 |
| 1440×900 | hell | 1,25 | 99,33 % | 4,95 |
| 1440×900 | dunkel | 1,32 | 99,37 % | 4,85 |
| 896×961 | hell | 1,63 | 99,05 % | 6,97 |
| 896×961 | dunkel | 1,66 | 99,07 % | 7,01 |

- **Geschlossen**: Das Taskbar-Band von 896×961 hielt 7,65 / 7,62 gegen die Ziele 7,45 / 7,52 und
  liegt jetzt bei 6,97 / 7,01. Ursache war kein Glyphenproblem, sondern Layout: der gesamte
  Taskbar-Inhalt saß 0,5 Punkte zu hoch, die Uhrzeit 1,5 Punkte zu weit rechts, das Suchsymbol
  1,5/1,0 Punkte daneben und der Abstand zwischen Flagge und Sprachkode 2 Punkte zu weit. Nach der
  Korrektur zeigt die Kreuzkorrelation für jedes Element `dx = dy = 0`; alle sechs Mittelwerte und
  alle sechs Pixelquoten sind gegenüber Runde 71 leicht besser, keine Kombination rutscht über eine
  Schwelle. Zusätzlich behoben: der Web-Host brach in etwa jedem dritten Start mit
  `FontFamily::Name("Semibold") is not bound` ab, weil egui neue Schriften erst im nächsten
  `begin_pass` anwendet — die Anmeldung passiert jetzt in `WebApp::new`.
- **Offen**: Die Kachel `Lager` (`stock`) öffnet weiterhin das Produktjournal statt
  `StockMovesModule` (in diesem Pass bewusst unangetastet); nach dem Start vergehen rund neun
  Sekunden, bis Wandbild und Taskbar gezeichnet sind (Aufnahme wartet auf ein stabiles Bild); der
  Arbeitsbaum hat keinen Git-Remote, der Push bleibt beim Nutzer.
- **Geprüft**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui -p socdof-core --all-targets
  -- -D warnings`, `cargo test -p socdof-ui` (479 lib, Integrationstests 8/10/17/2/12) und
  `trunk build --release` grün; Goldens nur der Desktop-Szenen neu erzeugt (24 Dateien, Diff nur die
  0,5-Punkt-Verschiebung und die Uhrkante).
- Belege: `docs/artifacts/gui-parity/desktop-72-*`, `rust-72-*` und
  `docs/artifacts/gui-parity/desktop-72-metrics.md`.

## Runde 73 · Beenden-Sperre, Anmelde-Übergang, Tray, Sperrbildschirm (2026-12-01)

- **Neu**: `QuitGate` (in `crates/ui/src/auth.rs`) besitzt Cooldown, Hinweis und Rückfrage; die
  Titelleiste des Desktop, die Anmelde-Leiste und die Sperrbildschirm-Leiste teilen es über
  `AuthState::quit_gate`. Cooldown 2 000 ms (`CONTROLS_COOLDOWN_MS`); der Nutzer sprach von drei
  Sekunden, die Referenz (`startControlsCooldown`, `DesktopWindowWorkspace.tsx:1155`) sagt zwei — die
  Referenz gilt. Ablauf: erster Klick öffnet die Rückfrage, ein Klick während der Sperrzeit öffnet
  stattdessen den Hinweis, der wiederum zur Rückfrage führt; „Schliessen“ beendet die App.
- **Behoben**: Der Sperrbildschirm hatte keine Möglichkeit, die App zu verlassen (der X fehlte),
  zeichnete seinen Kopf aber doppelt (eigene Kopf-Leiste plus `window_controls`) und schob die
  Sprachpille über den X-Knopf. Jetzt gibt es eine Leiste — minimieren, Vollbild, X, Sprachchip —
  der Chip sitzt in einem eigenen 150-Punkte-Slot, damit er mit längeren Übersetzungen nicht mehr
  unter die Knöpfe wandert.
- **Anmelde-Übergang**: `auth::desktop_transition` zeichnet 900 ms lang Karte, Marke und
  Fortschrittsbalken über dem Desktop; die Dauer läuft auf der Uhr, ein abgebrochener oder doppelter
  Login kann den Übergang also nicht hängen lassen. Belegt im Browser: `chrome-transition-*`.
- **Tray**: `tray_buttons()` liefert je Knopf eine `TrayAction`; ein Knopf ohne Wirkung kann damit
  nicht mehr entstehen. Der Lautsprecher ist als nicht verfügbar dargestellt (gedimmt, ohne
  Hover/Ziel, Tooltip `taskbar_sound_unavailable`), weil diese Edition keine Audio-Ausgabe hat.
- **Abgesichert**: `crates/ui/tests/desktop_chrome.rs` — Cooldown-Fenster, Hinweis auf Anmelde- und
  Sperrbildschirm, Tray-Tabelle und Übergang; sechs neue Goldens `tests/golden/chrome-*.txt`
  (Löschen/Schreiben nur mit `UPDATE_CHROME_SNAPSHOTS=1`), bestehende Goldens unverändert.
- **Geprüft**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui -p socdof-web --all-targets
  -- -D warnings`, `cargo test -p socdof-ui --test desktop_chrome` (5), `--test wizard` (13),
  `--test keyboard` (10), `--test forms`, `--test visual` (2, Goldens unverändert) und
  `trunk build --release` grün.
- **Belege**: `docs/artifacts/gui-parity/chrome-tray-{light,dark}.png`,
  `chrome-lock-{light,dark}.png`, `chrome-lock-quit-{light,dark}.png`,
  `chrome-transition-{light,dark}.png`.
- **Offen**: Der Hinweis-Dialog im Browser ist nicht als Aufnahme belegt (nur als Golden und Test);
  die Einstellungen als nächster App-Block sind unverändert.

## Runde 74 · Hinweis-Dialog und Taskbar-Pins belegt (2026-12-02)

- **Hinweis des X im Browser**: Der Klick in der 2-Sekunden-Sperre zeigt „Bist du sicher, dass du
  schließen möchtest?“ und schließt nichts. Damit der Zustand ohne Wettlauf entsteht, hält der
  Web-Host auf `window.__socdofCloseCooldown = true` denselben Cooldown am Leben, den ein
  geschlossenes Fenster startet (`quit_gate.window_closed`). Simuliert wird nur der Cooldown – X,
  Dialog und Beenden-Pfad bleiben die echten. Ablauf als Aufnahme belegt:
  `chrome-close-confirm-{light,dark}` (erster Klick → Rückfrage), `chrome-close-cooldown-{light,dark}`
  (Klick in der Sperre → Hinweis, nichts geschlossen), `chrome-close-reenabled-{light,dark}` (nach der
  Sperre fragt das X wieder).
- **Dabei behoben**: Der „Desktop wird vorbereitet“-Overlay wurde über `desktop_transition_until == 0`
  alle 900 ms neu gestartet und lag dabei über Dialogen und Tray – er startet jetzt einmal beim
  Wechsel in den angemeldeten Zustand (`was_signed_in`) und endet zuverlässig. Escape schließt die
  Beenden-Dialoge auf dem Desktop (`QuitGate::dismiss`).
- **Kalender- und Zahnrad-Knopf**: Beide Pins laufen über `activate_pin()`, das immer die App
  zurückgibt – ein stummer Klick ist strukturell ausgeschlossen. Der Kalender öffnet das
  Kalenderfenster (Monat/Arbeitswoche/Woche/Tag, Suche, Status-Chips, Raster), das Zahnrad die
  vollständige Einstellungsseite mit 14 Sektionen und dem echten Firmenprofil – kein leerer
  Platzhalter. Der Einstellungs-Block als eigener Pass bleibt unangetastet.
- **Abgesichert**: `the_calendar_and_settings_pins_open_their_apps` (beide Pins öffnen genau ein
  Fenster, melden ihre App, zeichnen ihr Glyph), `a_dialog_can_be_dismissed_without_quitting`
  (Escape/Abbrechen schließt ohne Beenden und setzt die Sperre nicht zurück). Bestehende Goldens
  unverändert, Schreiben weiterhin nur mit `UPDATE_CHROME_SNAPSHOTS=1`.
- **Geprüft**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
  `cargo clippy -p socdof-web --all-targets -- -D warnings`, `cargo test -p socdof-ui --test
  desktop_chrome` (7), `--test visual` (2, Goldens unverändert), `--test wizard` (13),
  `trunk build --release`.
- **Belege**: `docs/artifacts/gui-parity/chrome-close-{confirm,cooldown,reenabled}-{light,dark}.png`,
  `chrome-{calendar,settings}-pin-{light,dark}.png`, `chrome-tray-{light,dark}.png`.
- **Offen**: Ein echtes Fenster-Schließen vor dem X ist im Browser nicht als Aufnahme belegt (die
    Verdrahtung `WindowManager::last_closed → QuitGate` deckt der Logiktest); die Einstellungen als
  eigener Paritäts-Block folgen als Nächstes.

## Runde 75 · Einstellungen auf Referenzstruktur (2026-12-02)

- **Referenz**: `SOCDOF - TS/src/components/apps/SettingsModule.tsx` — sechs Navigationsgruppen
  (`overview` ohne Beschriftung, dann `display`, `company`, `system`, `accounts`, `admin`),
  fünfzehn Sektionen, Werkzeugleiste mit App-Kachel, Breadcrumb und Sektionssuche, je Sektion eine
  eigene Beschreibungszeile unter dem Titel, kein Positions-Badge.
- **Navigation**: `SettingsTab::Home` („Startseite“) ist neu und öffnet eine echte Übersicht — eine
  Arbeitsbereich-Karte plus zweispaltige Karten, die in die Sektionen führen. `SettingsTab::ALL`
  steht in Referenzreihenfolge (Home, Darstellung, Allgemein, Zahlungen, Briefkopf, Personalisierung,
  Sprache, Tastenkürzel, Audio, Benutzer, Rollen, Sicherheit, Aktualisierungen, Sicherung, Portable),
  `index()` läuft 0..14. Die sechs Gruppen liegen als `settings_nav()` mit `NavEntry::Tab` /
  `NavEntry::Unavailable` vor; `settings_sections()` liefert die Sektionen in derselben Reihenfolge.
- **Drei Sektionen der Referenz sind in diesem Host nicht leistbar**: `settings_nav_connections`
  (Drittanbieter-Sync braucht einen OAuth-Rundlauf und ist bewusst nicht geplant, Runde 152),
  `settings_nav_windows` (beschreibt die native
  Windows-App) und `settings_nav_reset` (Werksreset). Sie stehen als gedimmte Zeilen in der
  Navigation, ohne Klickpfad und mit dem Tooltip `settings_unavailable_hint` („In dieser Edition
  nicht verfügbar.“) — der Test schliesst aus, dass eine davon über eine andere Route erreichbar ist.
- **Kopfbereich**: die frühere Hero-Karte mit „02 / 14“ ist durch die Referenz-Werkzeugleiste ersetzt
  (App-Kachel, Breadcrumb „Einstellungen / <Sektion>“, Suchfeld rechts, 220 Punkte breit). Die Suche
  filtert die Sektionen über Label und Beschreibung und zeigt die Treffer als Ergebnisliste; ein
  leerer Treffer nennt das statt einen leeren Bereich zu lassen.
- **Seitenleiste**: 230 Punkte breit (`SETTINGS_SIDEBAR_WIDTH`), Gruppenbeschriftungen 10 Punkt nur ab
  der zweiten Gruppe, Einträge 36 Punkte hoch; im schmalen Layout werden die Beschriftungen über
  `settings_fitted_label` auf 148 Punkte gekappt, damit zwei Chips je Reihe passen und das Panel
  nicht unter 768 Punkte rutscht.
- **Sektionen**: der Kopf trägt jetzt `desc_key()` als Beschreibungszeile (25 neue Keys in de/en/fr/es,
  Katalog 2 878 Keys) und läuft über die volle Inhaltsbreite. `columns_select` zeigt den Wert nicht
  mehr doppelt über dem Auswahlfeld; die zwei Selects ohne eigenes Label (Sicherheits-Benutzer,
  Rolle in den Benutzern) haben jetzt `settings_active_user` bzw. `settings_users_col_role`.
- **Abgesichert**: `crates/ui/tests/settings_parity.rs` — Gruppenreihenfolge, jede Sektion genau
  einmal in Navigationsreihenfolge, Unavailable ohne Klickpfad und ohne doppeltes Label,
  Übersicht listet alle Sektionen und die Overview-Gruppe druckt keine Beschriftung, und jede der 15
  Sektionen rendert in hell und dunkel mit ihrer eigenen Beschreibung.
- **Belege**: `docs/artifacts/gui-parity/settings-{overview,general,states,search}-{light,dark}.png` —
  Startseite, Allgemein-Seite, Tooltip am gedimmten Eintrag und Suchzustand („sicher“ filtert auf
  „Sicherheit & Sitzungen“ und „Speicher & Backup“), jeweils hell und dunkel aus dem Release-WASM
  bei 896×961, DPR 2, ohne Konsolenfehler.
- **Geprüft**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
  `cargo test -p socdof-ui --lib settings` (43), `--lib gallery` (59), `--test phone` (17),
  `--test settings_parity` (5), `--test visual` (2, Goldens unverändert) und `trunk build --release`.
- **Offen**: Die Referenz-Seitenleiste trägt unter der Navigation noch eine Systemstatus-Karte mit
  GitHub-/Discord-Verknüpfungen; beides gibt es in dieser Edition nicht (kein Netzaufruf, kein
  Discord-Feature), deshalb bewusst nicht nachgebaut. Die übrigen Sektionen sind strukturell
  angeglichen, aber nicht Feld für Feld pixelgleich (die Referenzabstände der Formulare sind noch
  nicht einzeln vermessen).

## Runde 76 · Einstellungen: Allgemein Feld für Feld (2026-12-02)

Die Sektion „Allgemein & Stammdaten“ ist jetzt der Referenzabschnitt `general` statt eines
Sammelformulars; die übrigen Sektionen bleiben unverändert.

- **Kartenkopf**: `settings_card_header` zeichnet die Referenzkopfzeile (40-Punkte-Kachel mit
  `Icon::Building`, Titel „Unternehmensdaten & Finanzen“, Beschreibungszeile) über einer Haarlinie;
  `settings_divider` und `settings_block_heading` liefern die Zwischenüberschriften der Referenz
  (`BANKVERBINDUNG & STEUER-IDENTIFIKATION`, `ITALIENISCHE E-RECHNUNG (FATTURAPA & SDI)`,
  `SUPPORT- & KUNDENDIENST-WORKFLOW`).
- **Felder in Referenzreihenfolge**: Firmenname/Rechtsform (2 Spalten), Straße/PLZ/Land (3 Spalten),
  E-Mail/Telefon (2 Spalten), Steuernummer plus Währungsauswahl, Verweis auf die Zahlungsmethoden,
  fünf FatturaPA-Felder (IdTrasmittente, Codice Fiscale, Regime Fiscale, Codice Destinatario, PEC)
  mit dem grünen `SdI 1.2.2 Konform`-Badge und der Support-Workflow mit den zwei
  Chatter-Zuständen. Das Zahlungsband zeigt IBAN bzw. „Keine Bankverbindung hinterlegt“ und den
  Terminalstatus; der Knopf springt in die Sektion Zahlungen.
- **Modell**: `CompanyProfile` trägt `legal_form`, `sdi_transmitter_vat`, `sdi_fiscal_code`,
  `sdi_regime_fiscale` (Standard `RF01`), `sdi_default_recipient_code` (Standard `0000000`),
  `sdi_pec` und `support_default_chatter_expanded` (Standard `true`); `serde(default)` hält alte
  Profile lesbar, `normalize_profile` trimmt die neuen Textfelder. Die Währung ist ein Auswahlfeld
  der zehn Referenzwährungen; ein gespeicherter Wert ausserhalb der Liste bleibt unangetastet,
  solange niemand wählt.
- **Formate umgezogen**: Datumsformat, Sekunden und Zeitzone standen bisher in „Allgemein“; die
  Referenz führt sie zusammen mit der Währung im Block `Währung & Datumsformat` der Sektion Sprache.
  Dort liegen sie jetzt als gestapelte Controls (die 220 Punkte breite Auswahl würde in einem
  Zweispaltensatz das Telefonpanel sprengen) und werden mit demselben Speichern-Knopf persistiert.
- **Schmales Layout**: unterhalb `FORM_STACK_WIDTH` (560 Punkte) bekommen Währungs- und
  Regime-Auswahl eine eigene Zeile, der Support-Text die volle Breite und die beiden Zustände eine
  Zeile darunter — der Telefon-Sweep bleibt bei 432 Punkten ohne Überlauf.
- **Abgesichert**: `the_company_section_carries_the_reference_fields_in_order` prüft die zwanzig
  Feld- und Blockbeschriftungen in Zeichenreihenfolge (hell und dunkel) und dass Datumsformat und
  Zeitzone nicht mehr in dieser Sektion stehen; `the_general_draft_round_trips_the_reference_company_fields`
  schreibt die neuen Felder über `save_profile` und liest sie über `company_profile` zurück.
- **Geprüft**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
  `cargo test -p socdof-ui --lib settings` (44), `--lib gallery` (59), `--test phone` (17),
  `--test settings_parity` (6), `trunk build --release`; `--test visual` behandelt die
  Einstellungen weiter als semantische Szene, die Goldens sind unverändert.
- **Belege**: `docs/artifacts/gui-parity/settings-general-{light,dark}.png` (obere Hälfte) und
  `settings-general-lower-{light,dark}.png` (Bank, Zahlungsband, FatturaPA), Release-WASM,
  896×961, DPR 2, ohne Konsolenfehler; die acht Aufnahmen der Vorrunde wurden mit demselben Lauf
  neu erzeugt.
- **Offen**: Die Seitenkopfkarte über der Sektion wiederholt Titel und Beschreibung der Sektion —
  die Referenz hat dort nur die Werkzeugleiste und beginnt direkt mit der Sektionskarte; die
  Sektionskarten der übrigen dreizehn Bereiche tragen noch keinen eigenen Kartenkopf. Beides ist der
  nächste Schritt, ebenso die pixelgenaue Vermessung der Formularabstände.

## Runde 77 · Alle fünfzehn Einstellungssektionen mit dem Referenz-Kartenkopf (2026-12-02)

Jede Sektion beginnt jetzt mit genau einer Karte wie `SettingsModule.tsx`: 40-Punkte-Icon-Kachel,
Titel, Beschreibungszeile, Haarlinie, darunter die Felder. Der Seitenkopf über der Karte ist weg;
über der Sektion steht nur noch die Werkzeugleiste.

- **Struktur**: `settings.rs` bekommt `section_card` (Karte + `settings_card_header` + 12 Punkte +
  `settings_divider` + 12 Punkte) und führt alle fünfzehn Körper hindurch (Startseite, Bildschirme,
  Allgemein, Zahlungen, Briefkopf, Personalisierung, Sprache, Tastenkombinationen, Sound, Benutzer,
  Rollen, Sicherheit, Updates, Sicherung, Portable). `settings_section_heading` und seine zwei
  Aufrufer sind gelöscht, doppelte Titel entfallen; die Audio-Sektion verliert ihre eigene
  Icon-/Titelzeile, die der Kartenkopf jetzt liefert.
- **Felder**: Text- und Auswahlfelder sind 34 Punkte hoch (`px-3 py-2 text-xs` = 8 + 16 + 8),
  Knöpfe behalten 40; die Sektionssuche in Benutzer und Rollen nutzt dieselbe Höhe.
- **Behoben**: Der Hinweis der Bildschirm-Sektion lag über dem Erkennen-Knopf, weil
  `horizontal_wrapped` umgebrochene Zeilen am Zeilenanfang neu startete — Knopf und Hinweis stehen
  jetzt in eigenen Zeilen. Die acht Tastenkürzel-Beschriftungen waren Rohschlüssel und sind in
  de/en/fr/es übersetzt (Katalog 2 937).
- **Abgesichert**: `crates/ui/tests/settings_parity.rs` prüft für alle fünfzehn Sektionen Titel und
  Beschreibung in hell und dunkel, die Feldbeschriftungen in Referenzreihenfolge und dass keine
  Sektion die Beschreibung des gelöschten Seitenkopfs druckt (6 Tests).
- **Geprüft**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
  `--lib settings` (44), `--lib gallery` (59), `--test phone` (17), `--test settings_parity` (6),
  `--test visual` (2, 88 Goldens bewusst neu wegen Feldhöhe 40→34), `trunk build --release`.
- **Belege**: `settings-section-<sektion>-desktop-{light,dark}.png` und
  `settings-section-<sektion>-phone-light.png`, Release-WASM, 896×961 bzw. 432×961, DPR 2, ohne
  Konsolenfehler.

## Runde 78 · Formularabstände, Werkzeugleiste und Long-Seed (2026-12-02)

Die Abstände der Sektionen sind jetzt gemessene Tokens statt lokaler Zahlen, die Werkzeugleiste
bricht wie die Referenz um, und ein Long-Seed belegt die Telefonaufnahmen mit realistisch langen
Werten.

- **Tokens**: `tokens.rs` führt `SETTINGS_CARD_PADDING` 24 (`p-4 sm:p-6`), `SETTINGS_HEADER_GAP` 24
  (Kopf→Feldgruppe), `SETTINGS_GROUP_GAP` 16 (Gruppe→Gruppe), `SETTINGS_ROW_GAP` 16 (Zeile),
  `SETTINGS_COLUMN_GAP` 16 (Spalte), `SETTINGS_LABEL_GAP` 4 (Label→Feld), `SETTINGS_HELP_GAP` 4
  (Feld→Hilfetext), `SETTINGS_FIELD_STACK` 640 (`sm`) und `SETTINGS_SECTION_GAP` 24; jede Herleitung
  steht am Token. `FIELD_PADDING` wächst auf 12/8 (`px-3`), `components.rs` bekommt `card_padded`,
  `FORM_STACK_WIDTH` folgt `SETTINGS_FIELD_STACK`.
- **Gemeinsame Helfer**: `section_card` polstert mit 24, `settings_divider`/`settings_block_heading`
  nutzen die Gaps, `controls.rs` setzt Label- und Hilfetext-Gap. Fünf `ui.columns`-Blöcke sind auf
  `field_row` umgestellt: 16 Punkte Spalte, unter 640 Punkten gestapelt; kein Abschnitt patcht mehr
  lokal. (Der generische Ein-Spalten-Trick wurde verworfen, weil er mit einem Index-Fehler paniked.)
- **Werkzeugleiste**: unter 640 Punkten folgt `header()` dem `flex-wrap sm:flex-nowrap` der
  Referenz — Breadcrumb-Präfix `hidden sm:inline`, Sektionslabel mit Ellipse, Suchfeld in eigener
  voller Zeile. Vorher lag das Suchfeld bei 432 Punkten über „Einstellungen / <Sektion>“.
- **Long-Seed**: `seed_sheet --long-values` benennt den Administrator um („Maximiliane Konstanze
  Schmidt-Langenscheidt“) statt einen zweiten Benutzer anzulegen; ein zweiter Benutzer hätte den
  Ein-Konto-Auto-Login abgeschaltet und alle Aufnahmen auf dem Anmeldebildschirm landen lassen.
  Firmenname, Rechtsform, Adresse, E-Mail, Telefon, Steuer-ID, Bank, IBAN/BIC, SMTP, Terminal, SdI,
  Backup-Pfad, Portable-Ordner und Rolle tragen lange Werte (`target/seed-long.snapshot`, 626 688
  Bytes).
- **Beschriftungen**: Desktop-Kacheln kürzen einzeilig mit „…“ und zeigen den vollen App-Namen beim
  Überfahren; Startmenü-Zeilen und Taskbar-/Fensterknöpfe tragen denselben Tooltip.
- **Goldens**: 88 Dateien neu erzeugt; die Diffs sind ausschließlich Feldinhalt x 34→36
  (`FIELD_PADDING`) und die Folgen +4 (`light-de-drawer.txt`: Clip 33/34→35/36, „Pflichtfeld“
  428→432). Kein unerwarteter Szene-Diff.
- **Abgesichert**: `settings_parity` prüft zusätzlich die Tokens, die Stapelbreite und die
  Spaltenaufteilung (9 Tests).
- **Geprüft**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
  `--lib settings` (44), `--lib gallery` (59), `--test phone` (17), `--test settings_parity` (9),
  `--test visual` (2), `trunk build --release` (1m 27s).
- **Belege**: 30 × `settings-section-<sektion>-desktop-{light,dark}.png` (896×961) und 15 ×
  `settings-section-<sektion>-phone-long.png` (432×961) aus dem Release-WASM, DPR 2, je 0
  Konsolenfehler; alle fünfzehn Telefonbilder gesichtet (keine Überlappung, Kopfzeile zweizeilig,
  lange Werte in den Feldern, Nav-Chips mit „…“).
- **Offen**: Die funktionalen Lücken der Sektion bleiben (Werksreset, Monitor-Layout schreiben,
  Briefkopf in allen Renderern, echtes Nachtlicht); die Systemstatus-Karte der Referenz-Seitenleiste
  fehlt bewusst (kein Netzaufruf).

## Rechnungsliste auf der gemeinsamen Werkzeugleiste (2026-12-03)
- **Referenz**: `InvoicesModule.tsx` — Filtertabs, Suche, Vorlagen/Neu, Journal mit sieben Spalten und leerem Zustand.
- **Fertig**: Gemeinsame `compact_toolbar` für Einstellungen und Rechnungen; Segmentfilter mit Zählern, Suche, Icon-Knöpfe, Journal-Kopf, Statusbadges, Fälligkeit, Aktionen, zentrierter Leerzustand; »Offen« statt »Versendet«.
- **Belege**: `20-invoices.png` (leer), `21-invoices-list.png` (mit Daten), `22-invoice-detail.png`, `24-invoices-side-by-side.png`; alle 896 × 961, DPR 2, 0 Konsolenfehler.
- **Grün**: `cargo fmt --check`, clippy ui `-D warnings`, `--lib invoices` 14, `--lib i18n` 12, `settings_parity` 9, `phone` 17, `visual` 2 (8 Rechnungs-Goldens bewusst neu), Knopf-Runde 45/45, `trunk build --release`.
- **Import (Runde 137)**: Knopf „XML / FatturaPA importieren“ in der Werkzeugleiste, Dateiauswahl nativ über
  `rfd` und im Browser über einen eigenen Text-Picker. Der Entwurf entsteht nur im Formular (Nummer, Datum,
  Fälligkeit, Kunde über Namensabgleich, Positionen, Stempelsteuer); geschrieben wird erst beim Speichern.
  Fehler und Abbruch nennen den Grund im Fenster. Sechs neue Tests im Rechnungsfenster, elf Texte in vier
  Sprachen, Katalog 3 642. Der Parser steht seit Runde 136 (`domain::fattura_import::parse`).
- **Offen**: Formularzeile bei 896. Das Stammdaten-Hinweisband ist gebaut
  (`master_data_banner_follows_the_reference_condition`).

## Einkauf-Liste auf Referenzstand (2026-12-04)

- **Hero**: Kachel, Titel „Einkauf & Beschaffung“ und Untertitel wie `PurchasesModule.tsx`, rechts die beiden
  gestapelten Aktionen (orange „Nachbestellen (Amazon)“, violett „+ Neue Bestellung anlegen“); unter 560
  Punkten rutschen die Aktionen unter den Text.
- **Karten**: 2×2-Raster mit Beschriftung oben, farbigem Wert (neutral, Akzent, Erfolg, Warnung) und
  Icon-Kachel rechts; unter 640 Punkten eine Karte je Zeile.
- **Werkzeugleiste**: eine Karte mit Suchfeld und Status-Chips „Alle / Entwurf (n) / Bestellt (n) /
  Geliefert (n)“, Zähler aus der ungefilterten Liste.
- **Journal**: sieben Spalten (Nummer, Lieferant, Bestellt am, Lieferung, Brutto, Status, Aktionen), Badge je
  Zeile, Bearbeiten- und Löschen-Symbol; leerer Filter zeigt Warenkorb-Icon und
  „Keine Bestellungen in diesem Filter vorhanden.“
- **Belege**: `target/auth-final/30-purchases.png`, `31-purchases-filter-empty.png`,
  `32-purchases-side-by-side.png`; Rechnungsformular-Vergleich `25-invoice-form-side-by-side.png`.
- **Offen**: Amazon-Kanal nicht angebunden, Lieferantenfilter der Vorlage nicht in der Leiste, Formularfelder
  Datum/Betreff/Rabatt/SdI fehlen weiterhin im Rust-Entwurf.

## Rechnungsformular und Einkauf nebeneinander (2026-12-04)

- **Formular als Seite**: Das Rechnungsformular füllt jetzt das Rechnungsfenster wie `InvoicesModule.tsx` (Icon-Kachel, scrollender Körper, Aktionsleiste unten) statt eines zentrierten Modals über abgedunkelter Seite. Reihenfolge wie die Vorlage: Kunde, Datumszeile `TT.MM.JJJJ` (ISO wird beim Speichern akzeptiert), Betreffzeile, Positionen mit Rabattspalte, SdI-Karte, Notiz und Summen; unter 640 Punkten stapeln Positionskopf und SdI-Kopf, die Summen bleiben rechtsbündig.
- **Einkauf**: Hero ohne Karte (24-Punkt-Icon links, 20-Punkt-Titel, Untertitel auf der Seite), beide Aktionen in jeder Breite gestapelt; KPI-Werte 18 Punkte, Icon-Kacheln 34 Punkte mit ihrer eigenen semantischen Tönung; Journal-Köpfe wie die Vorlage (`Bestell-Nr.`, `Bestelldatum`, `Liefertermin`, `Gesamt (Brutto)`, `Lieferant`) in de/en/fr/es.
- **Belege**: `docs/artifacts/gui-parity/r82-purchases-{896,432}-{light,dark}.png` und `r82-invoice-form-{896,432}-{light,dark}.png` (TS links, Rust rechts), jeweils 0 Konsolenfehler.
- **Grün**: `cargo fmt --all -- --check`, clippy `-p socdof-ui --all-targets -D warnings`, `--lib` 484, `--test forms` 8, `--test settings_parity` 9, `--test visual` 2 (24 Goldens bewusst neu: Einkauf, Rechnungen, Dashboard), `trunk build --release`, Vorschau `http://127.0.0.1:3001/rust/` 200.
- **Offen**: dritter Fußknopf „Rechnung freigeben & Buchen (Post)“ braucht einen Buchungsschritt im Core; die Vorlage nutzt einen Datumswähler, Rust ein Textfeld; das Stammdaten-Hinweisband erscheint nur bei unvollständigem Profil.

## Anmeldung, Browser-Leinwand und Wizard-Vorlieben (2026-12-05)

- **Übergang**: Die Vorlage blendet ihre Anmeldeseite nur ein (`animate-fade-in`); der Rust-Host schob
  dazwischen einen eigenen Bildschirm „Desktop wird vorbereitet“ (900 ms, Karte, Fortschrittsbalken). Er ist
  ersatzlos weg: `auth::desktop_fade(ctx, theme, progress)` legt für `DESKTOP_TRANSITION_MS = 260` einen
  Schleier über den Desktop, in `gallery.rs` und im Web-Host gleich lang. Vorschau-Szene `AuthTransition`,
  `GalleryState::transition_preview`, der i18n-Key `desktop_preparing` (de/en/fr/es) und die Goldens
  `chrome-transition-{light,dark}.txt` sind entfernt; Test `the_sign_in_fades_into_the_desktop` hält fest,
  dass keine eigene Fläche gemalt wird.
- **Leinwand**: `crates/web/src/lib.rs` setzt die CSS-Box der Leinwand bei jedem Frame auf `100%` zurück und
  führt den Backing-Store über `ctx.pixels_per_point()` (Anzeige-Skalierung inklusive). eframe pinnt die Box
  auf die Punktgröße des zuletzt vermessenen Frames; nach einer Größenänderung des Panels blieb sie stehen,
  die App malte in der linken oberen Ecke und Klicks neben den Zielen. Die Einstellungen setzen den Zoom nur
  noch, wenn er abweicht.
- **Einrichtung**: `AuthState::create_account` speichert Sprache, Akzent und Darstellung zusätzlich als
  Vorlieben des neuen Kontos. Bisher landeten sie nur im Firmenprofil; der Arbeitsbereich startete nach der
  folgenden Anmeldung deshalb immer auf Deutsch.
- **Live geprüft** (1440 × 900, DPR 1,5, Browser): Assistent → Konto → Anmeldung → Desktop füllt das Panel,
  Startmenü öffnet, Suche `kont` filtert auf „Kontakte“, Enter öffnet die Kontakte-App, Escape führt zurück.
  Belege `docs/artifacts/gui-parity/r84-{desktop3,startmenu3,search2,contacts}.png`.
- **Grün**: `cargo fmt --all`, clippy `-p socdof-ui -p socdof-web --all-targets -D warnings`, `--lib` 486,
  `--test desktop_chrome` 7, Katalog 3.020 Keys, `trunk build --release` (zig-Wrapper `target/wasm-cc.bat`
  und `target/wasm-ar.bat`).
- **Offen**: „Abmelden“ im Energie-Menü des Startmenüs reagierte im Vorschaufenster nicht auf die gefahrenen
  Mausklicks (Hover und die übrigen Fußknöpfe schon) — der Pfad ist nur über Unit-/Gallery-Tests abgedeckt.
  Die Vorlieben-Korrektur wurde nach diesem Lauf gebaut, ist also im ausgelieferten Bundle noch nicht
  enthalten. Die Einstellungen sind in dieser Runde nicht Abschnitt für Abschnitt durchgeklickt.

## Datenverwaltung und Portable-Version (2026-12-05)

- **Ziel**: Datenordner in der Oberfläche wählen, Daten wirklich dorthin verschieben, beim nächsten Start
  von dort lesen, ungültige oder nicht beschreibbare Pfade ohne Datenverlust abfangen.
- **Neu im Core**: `crates/core/src/data_folder.rs` mit `validate_path_text` (leer, relativ, gleicher
  Ordner), `check_target` (Schreibprobe), `migrate` (Kopieren in `.socdof-part-*`, Größenvergleich,
  Umbenennen, erst dann Zeiger; bei Fehler Rücknahme) und dem Zeiger `location.json` im Standardordner.
  `DataPaths` trägt `portable` und benutzt den Zeiger nur, wenn dort wirklich `SOCDOF.db` liegt.
- **Oberfläche**: Der Abschnitt Portable zeigt den aktiven Datenordner mit Marke `Portable`/`Standard`,
  ein Ordnerfeld, `Ordner wählen …`, `Daten dorthin verschieben` und `Speichern`; Meldungen für Arbeit,
  Fehler und Erfolg stehen unter den Knöpfen. Nach einem erfolgreichen Verschieben steht der Schalter auf
  an und der Ordner ist für den nächsten Start gemerkt.
- **Browser**: `crates/web/src/storage.rs` legt je Ordner einen IndexedDB-Eintrag `folder:<pfad>` an, hält
  den alten `sqlite`-Eintrag als Rückfall und schreibt den Zeiger erst, wenn IndexedDB den Schreibvorgang
  bestätigt hat.
- **Live belegt** (1440 × 900): `/SOCDOF` → `/Portable/SOCDOF` verschoben („Daten kopiert · 1 Datei“),
  Marke springt auf Portable, nach Neuladen und erneuter Anmeldung liegen dieselben Daten im neuen Ordner;
  relativer Pfad und fremder Ordner ohne Schreibrecht melden ihren Text und lassen den aktiven Ordner
  stehen. Nach dem Neuladen nennt `localStorage` den Ordner `/Portable/SOCDOF-Daten` und IndexedDB hält
  `folder:/SOCDOF`, `folder:/Portable/SOCDOF` und `folder:/Portable/SOCDOF-Daten` mit je 1 212 416 B –
  die Anmeldung nach dem Neustart kam also aus dem verschobenen Ordner. Belege
  `docs/artifacts/gui-parity/r86-portable-{active,moved,error}.png`.
- **Grün**: `cargo fmt --all --check`, Clippy `-p socdof-ui -p socdof-core --all-targets -D warnings`,
  `--lib` Core 456, `--lib` UI, Katalog 3.054 Keys, `trunk build --release`.
- **Offen**: Der native Ordnerdialog (`rfd`) lässt sich in der Vorschau nicht bedienen; er ist über die
  Core-Tests und den Desktop-Pfad abgedeckt. Der alte Ordner bleibt als Sicherung liegen, im Browser
  verdoppelt das den IndexedDB-Platz.

## Einstellungen: Anzeige und Ton wirklich wirksam (2026-12-05)

- **Ziel**: Jede Einstellung soll sofort wirken, gespeichert werden und nach einem Neuladen wieder
  angewandt sein — nicht nur gemalt, sondern wirklich benutzt.
- **Anzeige**: Skalierung und Nachtlicht liegen in `native_display_settings_v1`. Vorher wandte sie nur
  der native Vorschau-Host an, im Browser galten sie nur bei geöffnetem Display-Tab. Jetzt liest der
  Host sie beim Start (`SettingsState::load_display_effects`) und setzt Zoom und Nachtlicht-Overlay in
  jedem Frame — auf Anmeldebildschirm, Desktop und in den Einstellungen.
- **Fehler dabei gefunden und behoben**: Die Leinwand nahm ihre Gerätegröße aus
  `ctx.pixels_per_point()`. Dieser Faktor enthält den Zoom bereits, deshalb malte die App bei 125 % nur
  80 % eines zu großen Canvas in die linke obere Ecke. `sync_canvas_size` nimmt jetzt
  `window.devicePixelRatio()`; jede Skalierungsstufe füllt das Panel.
- **Ton**: `crates/web/src/audio.rs` ist eine echte Web-Audio-Engine (ein wiederverwendeter Kontext,
  880 Hz, 70 ms Ausblenden, Lautstärke aus den Kontovorlieben, stumm bei `sound_enabled = false`).
  Klick beim Öffnen einer App und „Probehören“ im Sound-Tab; nativ bleibt der Knopf aus und der Hinweis
  „kein Audio-Backend“ steht nur noch dort, wo er stimmt.
- **Toter Schalter entfernt**: „Seitenleiste eingeklappt“ hatte keine Entsprechung in der Vorlage;
  Schalter, Textschlüssel und vier Locale-Einträge sind gelöscht (Katalog 3 053).
- **Live belegt** (1440 × 900): Skala 125 % und Nachtlicht gespeichert, Seite neu geladen — Anmelde-
  bildschirm, Desktop und Einstellungen kommen mit 125 % und warmem Tint, Lautstärke 80 % und
  „Aktiviert“ bleiben stehen, „Probehören“ startet einen Ton, Strg+K öffnet die Suche. Belege
  `docs/artifacts/gui-parity/r87-settings-{display-saved,shortcuts,audio-after-reload,after-reload-login}.png`,
  `r87-after-reload-desktop.png`, `r87-shortcut-ctrl-k.png`.
- **Grün**: `cargo fmt --all --check`, Clippy UI/Core `-D warnings`, Clippy Web (wasm32) `-D warnings`,
  `--lib` UI 491, Core 456, `--test settings_parity` 10, `trunk build --release`.
- **Offen**: Personalisierung wie die Vorlage (Hintergrundbild-Effekte, Startmenü-Optik, Schriftgröße),
  Werksreset, Monitor-Layout schreiben, Briefkopf in allen Renderern, Verbindungen & Kalender.

## Runde 79 · Anmeldung führt in den Desktop (2026-12-06)

- **Symptom**: Nach der Anmeldung — und genauso nach dem Entsperren eines automatisch gesperrten
  Arbeitsplatzes — blieb die Konto-Karte „Angemeldet · Aktiv“ mit „Jetzt sperren“/„Abmelden“ stehen,
  statt dass der Desktop erschien.
- **Ursache**: `auth()` las die Ansicht des Bildes erst **nach** `tick_sign_in`, also dem Abschluss
  der Anmeldung. Genau das Anmeldebild sprang damit auf `Unlocked` um und malte die Konto-Karte. Der
  Desktop kam erst im nächsten Bild — und dieses Bild forderte niemand an: das native Fenster zeichnet
  regulär erst nach 15 Sekunden neu, im Browser hängt es an Eingaben und Tab-Frames. Die Karte war
  also der letzte gezeichnete Frame und blieb sichtbar.
- **Fix**: Die Ansicht des Frames wird vor `tick_sign_in` genommen (und der Bild-Themewechsel benutzt
  dieselbe Ansicht), damit ein fertiges Anmeldebild das Anmeldeformular zeichnet statt der Karte. Für
  ein angemeldetes Konto überspringt `gallery()` die Karte (`takes_over_desktop`), fällt in denselben
  Frame in den Desktop-Zweig und fordert `ctx.request_repaint()` an. Der Web-Host setzt einen
  wiederhergestellten Zustand ohne Konto auf den Anmeldebildschirm zurück, statt eine Karte ohne Namen
  zu malen.
- **Tests**: `a_signed_in_session_paints_the_desktop_instead_of_the_account_card` und
  `a_sign_in_that_finishes_in_the_frame_does_not_paint_the_account_card` (UI `--lib`) lesen die
  gemalten Texte: Desktop-Icons vorhanden, „Angemeldet“ nicht.
- **Live belegt** (Browser, `/rust/`): Anmeldung → sofort Desktop ohne Konto-Karte im Bild davor.
  Belege `docs/artifacts/gui-parity/r89-login-before-signin.png`,
  `r89-before-fix-signin-card.png` (Zustand vor dem Fix), `r89-after-signin-desktop.png` (nach dem Fix).
- **Grün**: `cargo fmt --all --check`, Clippy UI/Web `-D warnings`, `--lib` UI 497, `--test
  desktop_chrome` 7, `--test visual` 2 (Goldens unverändert), `--test settings_parity` 12,
  `trunk build --release`.
- **Offen**: Die Konto-Karte selbst bleibt als Snapshot-Szene (`Unlocked`) für die Belegbilder
  bestehen; im laufenden Programm erscheint sie nicht mehr.

## Leinwandgröße, Geräteskalierung und der Desktop (2026-12-06)

- **Symptom**: Bei 1440 × 900 mit Geräteskalierung 2 stand nach einer Größenänderung der Vorschau ein
  eingefrorenes, gestrecktes Bild: acht Icons in einer Spalte statt 2 × 6, keine Taskbar im sichtbaren
  Bereich. Ein Klick oder eine neue Fenstergröße reparierte es, bis zur nächsten Änderung.
- **Ursache**: Nicht das Layout, sondern der Host. Die Leinwand ist eine CSS-Box von `100 % × 100 %`;
  der Browser setzt sie bei jeder Panel-, Split- oder Devtools-Änderung selbst neu, ohne ein
  Fenster-`resize` auszulösen. eframe misst die Fläche aber nur, wenn es zeichnet — es zeichnete nicht,
  also blieb die Bitmap der alten Größe über die neue Box gestreckt (und `ctx.screen_rect()` beschrieb
  die alte Fläche). Genau der Zustand, den ein Nutzer als „Raster in falschen Spalten, Taskbar
  daneben“ sieht.
- **Fix**: `observe_canvas_size` in `crates/web/src/lib.rs` beobachtet die Box mit einem
  `ResizeObserver` und stößt jeden Wechsel als `ctx.request_repaint()` an; `sync_canvas_size` gibt
  zurück, ob der Backing-Store nachziehen musste, und der Host fordert dann ebenfalls sofort einen Frame
  an. Damit liegen Fläche (`client × devicePixelRatio`), Punkte (`screen_rect`) und Gerätepixel im
  selben Bild zusammen. Kein Sonderfall für eine Auflösung: jede Box-Änderung, jedes Panel, jede
  Skalierung geht denselben Weg.
- **Messbar von innen**: `publish_view` legt pro geändertem Frame `screen`, `pixelsPerPoint`, `zoom`,
  `canvas`, `client` und `dpr` auf `window.socdofView`. Ein Screenshot des Vorschau-Panels skaliert auf
  die Panelgröße und taugt nicht als Maß; die Zahlen aus der Seite schon.
- **Gemessen** (Browser, `/rust/`, angemeldet als yYuri): 1440 × 900 DPR 2 → Screen 1440 × 900,
  PPP 2, Canvas 2880 × 1800, Client 1440 × 900; 1280 × 800 DPR 2 → 1280 × 800 / 2 / 2560 × 1600;
  720 × 520 DPR 2 → 720 × 520 / 2 / 1440 × 1040.
- **Belege**: `docs/artifacts/gui-parity/r90-1440x900-dpr2-desktop.png` (Raster 2 × 6, Taskbar mit
  Suche, Web-Vorschau, DE, Ton, Nachtlicht, Vollbild und Uhr vollständig), `-1280x800-dpr2-desktop.png`,
  `-720x520-dpr2-desktop.png`, `-1440x900-dpr2-login.png` und `-720x520-dpr2-login.png`. Für die
  Aufnahmen ist die Seite nur zum Abfotografieren per CSS-Transformation verkleinert — auf 70 % bei
  1440 × 900 und auf 85 % bei 1280 × 800 —, weil das Vorschau-Panel nur 1280 × 720 CSS-Punkte zeigt;
  720 × 520 wurde unskaliert aufgenommen. Die App rechnet dabei weiter mit der echten Größe (durch
  `socdofView` belegt), nur die Anzeige ist kleiner — sonst schneidet der Screenshot die Taskbar ab.
- **Grün**: `cargo fmt --all --check`, Clippy UI/Web `-D warnings`, `--lib` UI 497,
  `--test desktop_chrome` 7, `--test visual` 2 (Goldens unverändert), `--test settings_parity` 12,
  `trunk build --release`.
- **Anmeldung live durchgeklickt**: Im Browser bei echter 1440 × 900-Fläche (kein CSS-Trick) das
  Passwort eingegeben und abgeschickt. Nach dem Ladebild ist der **nächste gemalte Frame** der Desktop:
  `socdof_parity()` meldet `signedIn: true`, 22 Regionen, das Raster in zwei Spalten (x = 24 und 128),
  die Taskbar bei y = 859–891 innerhalb der 900 Punkte; `window.socdofView` meldet `screen 1440 × 900`
  und `canvas = client × devicePixelRatio`. Der Host schloss die Anmeldung vorher erst im Anmelde-Zweig
  ab und malte deshalb noch einen Frame des geleerten Formulars; `WebApp::update` ruft `tick_sign_in`
  jetzt vor der Bildschirmwahl auf.
- **Geräteskalierung erzwungen, Übergang bei DPR 2 gemessen**: Das Vorschaufenster des Editors meldet je
  nach Monitor 2,0, 1,5 oder 1,0 — eine Messung „bei Skalierung 2“ ist damit nicht reproduzierbar.
  `scripts/gui-parity/login-transition-capture.mjs` startet deshalb ein eigenes Chromium über Playwright,
  pinnt die Metriken mit `Emulation.setDeviceMetricsOverride` (1440 × 900, `deviceScaleFactor: 2`) und
  bricht ab, wenn `window.devicePixelRatio !== 2` ist; danach setzt es per echtem Mausklick ins
  Passwortfeld und `keyboard.type` die Zugangsdaten und tastet `socdof_parity()` in jedem
  `requestAnimationFrame` ab.
  Gemessen (`target/login-transition-summary.json`, Lauf vom 6.12.): Start **und** nach der Anmeldung
  `dpr 2`, `socdofView = { screen 1440 × 900, pixelsPerPoint 2, zoom 1, canvas 2880 × 1800,
  client 1440 × 900 }`. Frame-Folge nach dem Absenden: `auth-window` × 2 (Formular, während der Klick
  noch läuft) → `gate-empty` × 26 (Ladebild) → `desktop`. Danach **kein** `auth-window` mehr
  (`formFramesAfterLoading: 0`): die geleerte Konto-Karte erscheint nicht erneut, und der Desktop braucht
  genau **einen** Frame hinter dem Ladebild (`framesUntilDesktop: 1`). Desktop: `signedIn: true`,
  22 Regionen, 8 Kacheln in zwei Spalten (x = 24 und 128, y = 24 … 604), Taskbar `start [12, 859, 36, 36]`,
  `taskview [162, 859, 36, 36]`, `sound [1227, 863, 28, 28]`, `theme [1261, 863, 28, 28]`,
  `fullscreen [1295, 863, 28, 28]` — Unterkanten 891 bzw. 895, also innerhalb der 900 Punkte.
- **Belegdateien und ihr Verhältnis**: `docs/artifacts/gui-parity/r90-1440x900-dpr2-login-to-desktop.png`
  ist die neue Aufnahme aus dem erzwungenen DPR-2-Durchlauf (2880 × 1800 Bildpunkte = 1440 × 900 Punkte
  bei Verhältnis 2, ohne CSS-Transformation). `docs/artifacts/gui-parity/r90-1440x900-login-to-desktop.png`
  ist die ältere Aufnahme desselben Übergangs aus dem Vorschaufenster; die Datei hat 2160 × 1350
  Bildpunkte, also 1440 × 900 Punkte bei Verhältnis **1,5**. Sie bleibt als Zwischenstand liegen, belegt
  den Übergang bei Skalierung 2 aber nicht.
- **Offen**: Das native Fenster wurde nicht geprüft (dort gibt es kein Canvas-Resize, nur echte
  Fenstergrößen); der Hook `window.socdofView` bleibt als Messhilfe im Web-Build.
- **Desktop-Menüs und Taskleiste (2026-12-06)**: Drei Bedienelemente waren tot, obwohl der Code dafür
  existierte. (1) Die Sprachwahl der Taskleiste setzte nur `shell.language_modal`; `draw_language_modal`
  lief innerhalb der Schleife über die offenen Fenster — auf einem leeren Desktop erschien die Karte
  deshalb nie. Der Aufruf steht jetzt hinter der Schleife, und `Escape` schließt die Karte. (2) Das
  Wandpapier-Menü wird in `Order::Tooltip` gemalt und blieb über Startmenü, Befehlspalette, Task-Ansicht
  und Sprachwahl stehen; seine Fläche fing die Klicks der Knöpfe darunter ab, was wie „die Taskleiste
  tut nichts“ aussah. Ein Rechtsklick auf dem Wandpapier schließt jetzt zuerst alle Shell-Overlays, und
  jedes offene Overlay schließt die Desktop-Menüs — zwei Menüs stehen nie übereinander. (3) Der
  Lautsprecher war für jeden Host als nicht verfügbar gezeichnet, obwohl die Browser-Edition echten Ton
  hat (`crates/web/src/audio.rs`). `DesktopAppearance` trägt jetzt `sound_available` und
  `sound_enabled`; im Browser zeigt das Symbol den gespeicherten Zustand und ein Klick schaltet um
  (`preferences.sound_enabled`, dieselbe Ablage wie der Ton-Abschnitt der Einstellungen). Das native
  Fenster hat weiterhin kein Audio-Backend und zeigt den Lautsprecher deshalb als Status.
- **Bellage**: Live im Browser (Playwright, 1440 × 900, DPR 2, echte Maus- und Tastaturereignisse)
  geprüft: Sprachwahl öffnet auf leerem Desktop und schließt mit Escape, Startmenü verdrängt das
  Kontextmenü, Lautsprecher wechselt zwischen stumm und grün. Bilder
  `docs/artifacts/gui-parity/r91-desktop-menu-light.png`, `r91-desktop-menu-dark.png` und
  `r91-language-picker.png`.
- **Taskleisten-Fenstermenü und klickbare Overlays (2026-12-06)**: Der Rechtsklick auf einen
  angehefteten Knopf zeigte gar kein Menü; die Menüs, die es gab, reagierten nicht auf Klicks.
  (1) Die Taskleiste bekommt jetzt `taskbar_app_menu` mit `taskbar_menu_entries`: laufendes Fenster →
  Wiederherstellen/Fokussieren, Minimieren, Schließen; geschlossene App → nur „App öffnen“. Das Menü
  sitzt über der Leiste, verdeckt keinen Knopf und wird von `activate_pin`/`WindowManager` wirklich
  ausgeführt. (2) Alle Overlay-Flächen (Taskleisten-Menü, Wandpapier-Menü, Ordner-Menü, Ordner-Dialog
  samt Hintergrund, Task-Ansicht) malten in `Order::Tooltip`; solche Flächen sind nicht trefferfähig,
  die Zeilen wurden gezeichnet, reagierten aber nie. Sie malen jetzt in `Order::Foreground`.
  (3) Die Leiste löschte ihr Menü bei jedem Primärklick, also auch bei dem Klick auf eine Menüzeile
  darüber; jetzt nur noch, wenn der Klick wirklich auf der Leiste landet. Menüzeilen melden ihr Rechteck
  an den Parity-Hook (`menu-entry`), damit Tests und Sonden sie über ihre Beschriftung treffen.
- **Beilage**: `--test taskbar_menu` (4 Tests) klickt mit echten egui-Ereignissen: Rechtsklick auf den
  Pin, dann jede Aktion einmal, danach der Fensterzustand (minimiert, wieder fokussiert, geschlossen,
  neu geöffnet); der Wandpapier-Eintrag öffnet die App; Escape, Wandpapier-Klick und Startmenü schließen
  das Menü. Live im Browser (Playwright, echte Maus): Pin-Rechtsklick zeigt „App öffnen“, Escape
  schließt, die Starttaste verdrängt das Menü, Wandpapier-Rechtsklick listet zehn Einträge, „Widgets“
  öffnet die App. Bilder `docs/artifacts/gui-parity/r95-taskbar-menu-light.png`,
  `r95-taskbar-menu-dark.png`, `r95-desktop-menu-light.png`, `r95-desktop-menu-dark.png` und
  `r95-desktop-menu-entry.png`.
- **Erledigt (2026-12-06, Runde 96)**: Der Browser-Host zeichnet keine Vollbilder mehr. Er ruft
  `desktop_with_content` mit den `*_window`-Renderern der Module auf, behält den `WindowManager` über
  die Frames und veröffentlicht `windows: [{app, title, minimized, active}]` im Parity-Hook. Ein
  laufender Knopf bietet Fokussieren, Minimieren und Schließen, ein minimierter Wiederherstellen und
  Schließen; jede Aktion ändert den Zustand. Das Menü kennt seine Höhe vorher und wird an der Oberkante
  gesetzt, sitzt also im ersten sichtbaren Bild richtig. Escape verbraucht der Frame, solange das Menü
  offen ist — vorher schloss dieselbe Taste zusätzlich das Modulfenster (dessen Escape heißt „zurück“).
  Live gegen den Release-Build belegt (1440 × 900, DPR 2, echte Maus, hell und dunkel):
  `r96-taskbar-window-light.png`, `r96-taskbar-running-menu-light.png`,
  `r96-taskbar-minimized-light.png` und die drei dunklen Gegenstücke.
- **Erledigt (2026-12-07, Runde 97)**: Rechtsklick auf eine Desktop-Kachel und auf eine
  Startmenü-Kachel öffnet jetzt dasselbe App-Fenstermenü wie ein Taskleisten-Knopf — geschlossene App
  → „App öffnen“, minimiert → Wiederherstellen/Schließen, sichtbar → Fokussieren/Minimieren/Schließen;
  keine toten Einträge. Das Menü sitzt mit der Oberkante am Mauszeiger (geklemmt über der Leiste),
  also im ersten Bild richtig. Startmenü-Kacheln melden `start-tile` an den Parity-Hook, das
  Startmenü bleibt hinter der Karte offen und schließt beim Ausführen eines Eintrags.
  Vollbild wirkt im Browser wirklich: `DesktopOutcome::toggle_fullscreen` aus Tray, Wandpapier-Menü,
  Startmenü und Fensterkontrollen, im Web-Host über die Fullscreen-API (`false → true → false`
  gemessen), weil der Web-Runner `ViewportCommand::Fullscreen` ignoriert. Der Desktop-Aufbau des
  Web-Hosts wurde dabei neu geschrieben und mit beiden Sonden geprüft. Belege
  `r97-tile-menu-{light,dark}.png`, `r97-start-tile-menu-light.png`.
- **Erledigt (2026-12-07, Runde 98)**: „An Taskleiste anheften“ und „Von Taskleiste lösen“ verändern
  die Leiste wirklich; die feste `PINNED_TASKBAR`-Tabelle ist nur noch Startzustand, `ShellState`
  trägt die Pin-Liste, und der Web-Host speichert sie im `DesktopLayout` (`taskbar_pins`), die Leiste
  zeichnet aus dieser Liste. „Vom Desktop entfernen“ blendet die Kachel über eine Versteck-Liste aus
  (`IconGrid::hide`, `DesktopLayout::hidden_icons`); eine verborgene Kachel bietet im Startmenü-Menü
  „Zum Desktop hinzufügen“ statt einer zweiten Entfernen-Zeile. Der Upload-Eintrag des Wandpapier-Menüs
  öffnet den Browser-Dateidialog (`image/*`), dekodiert das Bild und speichert es als Konto-Hintergrund;
  Abbruch lässt das bisherige Bild stehen. Dabei kam ein echter Web-Host-Fehler ans Licht: eine
  normale Anmeldung rief nie `apply_user_session` auf, weil `tick_sign_in` vor dem Zweig fertig wird —
  Vorlieben, Hintergrund und Layout wurden nach dem Anmelden also nie geladen. `begin_session` startet
  die Sitzung jetzt beim Übergang (Wizard-Wahl, Vorlieben, Layout) und läuft pro Anmeldung einmal.
  Live belegt (Playwright, echte Maus, Reload-Runden): Anheften → Knopf in der Leiste → Reload → bleibt;
  Ablösen → Knopf weg → Reload → bleibt weg; Entfernen → Kachel weg → Reload → bleibt weg, über das
  Startmenü zurückgeholt; Upload → Hintergrundbild blau sichtbar → Reload → bleibt (Hash 6b90e8f2 →
  6d94e382), Abbruch → unverändert. Alle Taskleisten-Knöpfe (Start, Task-Ansicht, Theme, Ton, Vollbild),
  der Sprachchip und jeder Eintrag des Wandpapier-Menüs (Widgets, Haftnotiz, Task-Ansicht, Ordner,
  Anordnen, Raster, Vollbild, App Store, Einstellungen) ändern messbar etwas. Belege
  `r98-tile-menu-{light,dark}.png`.
- **Erledigt (2026-12-07, Runde 99)**: „+ Neuer Ordner“ ist reload-fest: der Web-Host lädt
  `DesktopLayout.folders` beim Sitzungsstart (Dateien folgen über `folder_id`) und speichert die
  Liste bei `folders_changed`; nach dem Reload mit erneuter Anmeldung steht der Ordner da und die
  hochgeladene Datei liegt im selben Ordner. Das Ordnermenü hat „Vom Desktop entfernen“; verborgene
  IDs reisen in `DesktopLayout.hidden_folders`, der Desktop malt die Kachel nicht mehr, und das
  Wandpapier-Menü bietet „Verborgene Ordner einblenden“ nur bei verborgener Kachel an (kein Eintrag
  ohne Ziel). Ziehen und Anordnen speichern jetzt `icon_positions`; die Kachel kehrt nach dem Reload
  auf ihre Zelle zurück. Fenstergeometrie bleibt bewusst Sitzungssache: ein Browser-Reload startet
  ohne offene Fenster, es gibt also kein sichtbares Versprechen, das brechen könnte. Neue
  Parity-Ziele: `folder`, `folder-tab`, `asset`, `modal-button`. Live belegt (echte Maus,
  Reload-Runden): Ordner anlegen → Kachel erscheint → Reload → da; Datei in den Ordner → Dateien-Tab
  zeigt sie → Reload → im selben Ordner; Ordner verstecken → Reload → bleibt weg → Wandpapier-Menü
  holt ihn zurück; gezogene Kachel → Reload → gleiche Zelle. Runde-98-Sonde weiter grün. Belege
  `r99-folder-{created,file,file-reloaded}.png`.
- **Erledigt (2026-12-07, Runde 100)**: Ein reiner Browser-Reload ohne Passwort bleibt in derselben
  Sitzung: der Host legt das Token der angemeldeten Registerkarte in `sessionStorage` und setzt es
  über `AuthState::resume` fort (aktives Token, aktives Konto, `touch_session`); Sperren/Abmelden
  löscht es. Damit gilt auf reinem Reload: angelegter Ordner samt Datei wieder da, verborgener Ordner
  bleibt weg, ein vollständig aufgelöster Ordnerbestand bleibt leer (kein Startzustand, kein
  Default-Ordner, kein Ordner-Eintrag im Wandpapier-Menü). Die Desktop-Steuerleiste wurde mit echter
  Maus durchgeklickt: Minimieren minimiert das aktive Fenster, Vollbild wechselt in den Browser-
  Vollbild und zurück, das X beendet die App am Shutdown-Screen, ein Reload startet sie in derselben
  Sitzung wieder. Fenstergröße/-position bleiben Sitzungssache, und kein sichtbares Angebot verspricht
  ihre Fortdauer (der Desktop öffnet nach einem Reload keine Fenster).
- **Offen**: Das native Fenster ist von Hand zu prüfen (es speichert Pins, Versteck-Liste und Ordner
  im selben Layout); Fenstergeometrie im Browser bleibt absichtlich ungespeichert.
- **Erledigt (2026-12-07, Runde 103)**: Die neun Einzel-Apps sind jetzt jede für sich gegen ihre
  Vorlage geprüft — jede als natives Bild gerendert und mit dem TS-Modul verglichen. Gefunden und
  an der Wurzel behoben: **Produkte** zeigten fünf der zehn Spalten der Vorlage; die Liste läuft
  jetzt über die volle Fensterbreite (Name, Artikelnummer, Kategorie, Einkaufspreis,
  Verkaufspreis, Marge, Bestand, Status), Beträge rechtsbündig wie in `ProductsModule.tsx`, und die
  Währung kommt aus dem Firmenprofil statt aus einem festen `€`. **Buchhaltung** zeigt das Journal
  über die volle Breite. **Berichte** schrieb `0.00 h` in der deutschen Oberfläche (jetzt `0,00 h`,
  englisch weiter `0.00 h`), die Rechnungstabelle stand in einer schmalen Spalte (jetzt volle
  Breite, Brutto rechtsbündig) und der Bildschirm zeigte trotz drei Rechnungen nur Nullen, weil er
  mit der Uhr des Rechners neu lädt und die Beispieldaten aus dem 30-Tage-Fenster fallen, sobald
  der Tag weiterläuft — die Uhr ist für Vorschau und Goldens jetzt festgelegt, die Szene legt die
  Beispielrechnungen an, und das Bild zeigt wieder 410,25 € Brutto und 1,50 h. **Projekte,
  Flotte und Restaurant** schrieben Beträge und Stunden mit Punkt (`0.00 €`, `0.0 h`); sie nutzen
  jetzt denselben deutschen Betragsformatierer wie Rechnungen und Kasse und ein sprachabhängiges
  Stundenformat (`5,4 h` / `5.4 h`). **Rechnungen, Kasse, Einkauf und Einstellungen** entsprechen
  ohne Änderung der Vorlage (Belege unten). Offen bleibt der **App Store**: die Vorlage beginnt mit
  einem Farbverlaufs-Hero samt drei Kennzahlen und schaltet zwischen „Alle Apps“ und „App-Pakete“
  um, mit einem Paket-Katalog dahinter; die Rust-App zeigt nur die Modulliste — deshalb steht der
  App Store jetzt auf `teilweise`. Belege (hell und dunkel):
  `docs/artifacts/gui-parity/r103-{invoices,products,pos,purchases,accounting,reports,app-store,settings-general,projects}-{light,dark}.png`;
  Goldens bewusst neu: `light|dark-{de,en,fr,es}-reports.txt`; Prüfläufe: `cargo fmt --all -- --check`,
  Clippy `-p socdof-ui --all-targets -D warnings`, `--lib` 501, `--test visual` 2 (Update und Prüfung).
- **Erledigt**: App-Store-Hero und App-Pakete, Produktbild (Emoji-Kachel) und die Spalten „An Kunden
  vergeben“ und „Aktionen“ der Produktliste. Das Browser-Bundle lässt sich seit Runde 137 wieder bauen
  (`clang`/`wasm-ld` aus MSYS2).
- **Erledigt (Runde 140)**: Die **Briefkopf-Sektion** ist angeschlossen. `crates/core/src/letterhead.rs`
  liest `native_letterhead_settings_v1` und liefert Geschäftsführer, Handelsregister, Kammer,
  Berufsbezeichnung und bis zu vier eigene Fußzeilen; `load_company_profile` gibt sie als
  `CompanyProfile.letterhead_lines` an alle Renderer, PDF (rechts über dem Adressfeld) und DOCX drucken
  sie, leere Felder fallen weg. Alte JSON-Werte laden Standardwerte. Die **Rollen-Tabelle** in den
  Einstellungen hatte feste Grid-Spalten, die über die Karte hinausliefen (Typ/Aktion außerhalb des
  Panels); jetzt feste Spaltenanteile mit umbrechender Beschreibung, `settings_parity` grün.
- **Erledigt (Runde 139)**: Der Fußknopf **„Freigeben & Buchen“** setzt den Entwurf auf `Sent` und bucht jede
  Position mit Artikelbezug als Lagerjournal-Zeile aus (`Rechnung <Nr> Pos <n>`); ein zweiter Klick bucht
  nichts doppelt, ein Storno bucht genau die gebuchten Mengen zurück. Der **Verkaufskanal** (Direkt, Amazon,
  eBay, Webshop) ist ein gespeichertes Feld mit Schema v26 und Formularauswahl; das PDF schreibt
  „Kanal: Amazon“. **Briefkopfwerte** (Name, Anschrift, Steuernummer, USt-IdNr., Bank, E-Mail, Telefon)
  stehen in PDF, Druck und DOCX aus denselben Einstellungen, ohne Platzhalter. Datum, Betreff, Rabatt und
  SdI waren bereits vorhanden und bleiben durch `stores_dates_subject_discount_and_the_sdi_block` belegt.
- **Erledigt (Runde 138)**: „An Kunden vergeben“ zählt jetzt die Einheiten der nicht stornierten
  Rechnungen, nicht mehr nur die Kasse. `InvoiceLine.product_id` speichert den Artikelbezug
  (`ALTER TABLE invoice_lines ADD COLUMN product_id TEXT`), die Kasse reicht ihren Artikel weiter, und
  das Rechnungsformular fügt über „Artikel wählen“ eine verknüpfte Position an. Test
  `a_position_from_the_product_list_keeps_its_link_and_counts_for_the_customer` (der Storno gibt die
  Einheit zurück), `--lib products` angepasst. Das echte Produktbild statt Emoji ist in Runde 152 umgesetzt.
- **Erledigt (2026-12-07, Runde 104)**: Die beiden offenen Lücken aus Runde 103 sind geschlossen.
  Der **App Store** beginnt jetzt mit dem farbigen Kopffeld der Vorlage (dunkles Indigo-Feld, mittlerer Ton des Referenzverlaufs)
  samt Titel, Beschreibung und den drei Kennzahlen Apps, Aktiv und
  Pakete — die Zahlen kommen aus dem geladenen Modulkatalog und dem Paketkatalog, nicht aus
  festen Werten. Darunter schaltet `Alle Apps (20)` / `App-Pakete (4)` um; die Suche filtert beide
  Listen, jede hat einen eigenen Leerzustand. Vier App-Pakete (Schule, Handel/ERP, Gastronomie,
  Office) liegen im Core, zeigen je Modul den echten Zustand (`Kalender · Aktiv`), den Fortschritt
  `3 / 5` und schalten mit `Paket installieren` die inaktiven, lizenzierten Module über `set_active`
  ein — gesperrte und Systemmodule bleiben außen vor, die Änderung landet sofort in Desktop und
  Dashboard. Die **Artikelliste** trägt jetzt die zehn Spalten der Vorlage: Miniatur (Emoji-Kachel),
  Name, Artikelnummer, Kategorie, Einkaufspreis, Verkaufspreis, Marge, Bestand, „An Kunden
  vergeben" und eine Aktionsspalte mit Bearbeiten, Bestand buchen, Duplizieren und Löschen.
  „An Kunden vergeben" zählt die Einheiten der echten Kassiervorgänge (die Referenz zählt
  Rechnungspositionen; die Rust-Rechnungsposition hat noch keinen Produktbezug), Beträge bleiben
  rechtsbündig und deutsch. 28 neue Texte in vier Sprachen (Katalog 3.154); neue Tests für Paket-
  Installation, Paketfilter und die Kundenzuordnung; der App-Store-Check der visuellen Suite prüft
  den neuen Aufbau über den Tab `Alle Apps (20)`. Belege (hell und dunkel)
  `docs/artifacts/gui-parity/r104-{products,app-store,app-store-bundles}-{light,dark}.png`;
  keine Golden-Datei geändert. Prüfläufe: `cargo fmt --all -- --check`, Clippy
  `-p socdof-ui --all-targets -D warnings`, `--lib` 504, `--test visual` 2 (Update und Prüfung).
- **Erledigt (2026-12-07, Runde 105)**: Die App-Store-Karten sind jetzt so bedienbar wie
  `AppStoreModule.tsx:1114-1155`: links in der Fußzeile der Zustand `Betriebsbereit`/`Verfügbar`,
  rechts `Öffnen` (derselbe Pfad wie Startmenü und Doppelklick, Berechtigung eingeschlossen) und der
  Umschalter Aktivieren/Deaktivieren. Jedes Paket legt über `Desktop-Ordner` einen Ordner mit seinen
  Modulen an; der Name stammt wie in der Vorlage aus einem eigenen Ordner-Schlüssel
  (`Schule & Bildung`, `Handel & ERP`, `Gastronomie & Kasse`, `Office & Organisation`), nicht aus dem
  Kartentitel, und der Ordner wird im Desktop-Layout gespeichert. Die Aktionen reisen als
  `open_request`/`folder_request` durch den Modulzustand und werden in
  `GalleryState::serve_app_store_requests` ausgeführt, sodass ein Test sie ohne Fenster prüft.
  Fünf Texte plus vier Ordner-Namen in de/en/fr/es (Katalog 3.163). Belege `docs/artifacts/gui-parity/r105-{app-store,app-store-bundles}-{light,dark}.png`.
- **Erledigt (2026-12-08, Runde 106)**: Filterleiste, Kartenkopf und Desktop-Nadel des App Stores.
  Fünf Status-Chips (`Alle Module`, `Aktiviert`, `Verfügbar`, `Finanziell aktiv`, `Auf Desktop`) tragen
  die Zahl der Karten, die sie zeigen (`filter_count` aus dem geladenen Katalog) und filtern das Raster
  (`AppStoreFilter`, `filtered`); `Finanziell aktiv` folgt dem `isFinancial`-Merkmal der Vorlage. Der
  Kartenkopf zeigt rechts den Status-Chip `Aktiv`/`Inaktiv`, bei aktiven Modulen die Nadel
  (`Pin`/`PinOff`) und darunter vier Tag-Pillen aus `StoreModule::tags`. Die Nadel legt das Modul auf
  die nächste freie Desktop-Kachel und nimmt es wieder weg; die Reihenfolge liegt in
  `DesktopLayout::desktop_pins` und wird beim Anmelden wiederhergestellt, `Auf Desktop` zählt nur
  Karten dieses Rasters. 78 Texte in de/en/fr/es (Katalog 3.242). Belege
  `docs/artifacts/gui-parity/r106-app-store-{light,dark}.png`.
- **Erledigt (2026-12-08, Runde 107)**: Die noch nicht verglichenen Apps wurden gerendert. **Support**
  schrieb `1.50 h` mitten in der deutschen Oberfläche; `hours_label` folgt jetzt der Sprache
  (`1,50 h`/`1.50 h`), auch in der Rechnung aus einem Ticket, mit Test `hours_follow_the_interface_language`.
  Das **Projekt-Portfolio** war nie mit Daten gerendert: die Vorschau-Szene legt jetzt zwei Projekte
  und vier Aufgaben über den echten Store an (`projects::seed_projects`), sodass Kennzahlen,
  Portfolio, Kanban und Aufgabenliste prüfbar sind. Neun Beispieltexte in de/en/fr/es (Katalog 3.251).
  Belege `docs/artifacts/gui-parity/r107-{projects,support}-{light,dark}.png`.
- **Erledigt (2026-12-08, Runde 108)**: Die Projektliste zeigt je Projekt eine Portfoliokarte der
  Vorlage: Code-Chip, Status-Pille in den Referenzfarben, Titel, Kunde, Zeitraum, Aufgaben (n/m) mit
  Prozentwert über einem Fortschrittsbalken und Budget; die Karte wählt das Projekt. Der feste
  520-px-Scrollbereich, der die zweite Karte zerschnitt, weicht der Fensterhöhe. Neuer Key
  `projects_period` (Katalog 3.252), Test `portfolio_period_follows_the_interface_language`,
  Die Projekte-Szene hat keine Goldendatei, es ändert sich also kein Golden; Belege
  `r108-projects-{light,dark}.png`.
- **Erledigt (2026-12-08, Runde 109)**: Jede Portfoliokarte trägt jetzt auch den „Erfasst“-Block
  (Stunden und abrechenbarer Wert, grün) und die vier Fußzeilen-Aktionen Kanban, Abrechnen, Bearbeiten,
  Löschen als getönte Chips in den Referenzfarben; die Aktionen greifen (Brett, Rechnung, Formular,
  Rückfrage) und nehmen den Kartenklick nicht weg. Drei Keys, Katalog 3.255, Belege
  `r109-projects-{light,dark}.png`.
- **Erledigt (2026-12-08, Runde 110)**: Die Trefferflächen der Kartenchips sind mit synthetischen
  Klicks abgesichert, und die Tests haben eine echte Fehlfunktion aufgedeckt: die Oberfläche setzte vor
  der Aktionsauswertung `selected`, „Abrechnen“ und „Bearbeiten“ wählten das Projekt also mit aus. Aktion
  und Auswahl sind jetzt getrennt (`apply_card_action`); nur Kartenklick und Kanban wählen, die drei
  anderen Aktionen geben ihre Arbeit zurück. „Löschen“ bestätigt auf der eigenen Karte. Drei neue
  Tests, Katalog unverändert 3.255, Ausgabe unverändert (Screenshots byte-gleich zu Runde 109).
- **Erledigt (2026-12-08, Runde 111)**: Die Flotte ist erstmals mit Daten gerendert und folgt
  `FleetModule.tsx`: GoBD-Chip in der Kopfzeile, vier Kennzahlen (Strecke, Dienstfahrten mit Anteil,
  Tankkosten, Fuhrparkgröße), Tabs mit Zählwerten, Fahrtenbuch als Acht-Spalten-Tabelle, Fahrzeugkarten
  mit Kennzeichen-Chip, Status, Stammfahrer, HU/TÜV und „Fahrten anzeigen“, Belege mit Menge und Preis
  je Einheit. Neunzehn Keys, Katalog 3.274, Vorschau-Szenen `fleet`, `fleet-vehicles`, `fleet-fuel`,
  Belege `r111-fleet-*`.
- **Erledigt (2026-12-08, Runde 112)**: Die Flotte lässt sich bedienen und das ist mit echten Klicks
  belegt. Formulare und Löschrückfrage öffnen als `egui::Window`-Dialog über der Liste, die
  Tab-Aktionen sitzen im Kopfbereich über den Kennzahlen, die Tabs sind unterstrichene Reiter. Die
  Bedienelemente tragen stabile IDs (`button_with_id`, `icon_button_with_id`, `fleet_tab`,
  `text_action`), damit Maus, Tastatur und Test dasselbe Widget treffen. Test
  `pointer_flow_switches_tabs_filters_and_edits_record` fährt gegen einen echten `Store`: Tab-Wechsel,
  „Fahrten anzeigen“, Fahrt anlegen/bearbeiten/löschen, Beleg anlegen/bearbeiten/löschen, Escape
  schließt erst den Dialog und verlässt dann das Modul. Gegenprobe: ohne `insert_fleet_trip` schlägt
  der Test fehl. Neue Szene `fleet-form`, Belege `r112-fleet-trip-dialog-{light,dark}.png` und
  `r112-fleet-logbook-{light,dark}.png`.
- **Erledigt (2026-12-08, Runde 113)**: Die Aktionsknöpfe der Flotte sitzen in der Kopfkarte selbst,
  rechts neben Titel und GoBD-Chip vor dem Zurück-Knopf — dieselbe Anordnung und dieselben vier
  Aktionen wie `FleetModule.tsx` (`btn-export-logbook-csv`, `btn-add-trip`, `btn-add-vehicle`,
  `btn-add-fuel`), auf schmalen Fenstern gestapelt. Der CSV-Export läuft in beiden Hosts: der Knopf ist
  immer sichtbar, `FleetState::csv_export` baut Name und GoBD-Body, und `file_save::save_document`
  reicht die Bytes im Browser als Blob-Download bzw. im Desktop an den Speichern-Dialog. Der
  Klicktest prüft den Export inhaltlich (BOM-Kopf, Kopf plus eine Zeile je Fahrt, Kennzeichen) und
  wird rot, sobald die Exportzuordnung entfernt wird. Belege
  `r113-fleet-header-{logbook,vehicles}-{light,dark}.png`.
- **Offen (Flotte)**: Der vierte Tab „Auswertung“ bleibt eine Rust-Erweiterung der Vorlage, im Browser
  landet der Export im Download-Ordner (kein eigener Speicherort wählbar), und ein Wartungsmodul   gibt es in der Vorlage wie hier nur als HU-Datum. Restaurant ist in Runde 114 nachgezogen.
- **Offen**: Projekt-Portfolio ohne das dreispaltige Kartenraster der Vorlage, ohne den Löschdialog der
  Vorlage (die Rückfrage steht auf der Karte) und ohne Kategorie-Chips über der Liste. Der Web-Host
  führt die Desktop-Nadel des App Stores noch nicht aus. Das Produktbild als Datei statt Emoji ist in Runde 152 umgesetzt.
- **Erledigt (2026-12-11, Runde 124)**: **Handbuch, Übersicht und Versionsliste** zeigen die
  Inhalte der Vorlage statt kurzer Nacherzählungen. Ein Generator liest die 20 Kapitel aus
  `DocumentationApp.tsx` und schreibt `documentation_content.rs` (60 Blöcke: Überschriften, Absätze
  mit fetten Teilen, Aufzählungen, vier Hinweistöne, zweispaltige Karten) sowie 228 Schlüssel je
  Sprache; die Übersicht hat die zehn Modulkarten mit grüner Prüfzeile. `documentation_releases.rs`
  hält 277 Versionen (25.2.27 bis 18.3.0) — die Vorlage führt sie statisch in `version.ts` und
  `versionArchive.ts`, nicht aus Git. Chips „Aktuell“/„Alle“/„V25“–„V18“, 15 sichtbar,
  „Weitere Releases laden“ +20, Zählzeile „15 von 68 Releases“. Community-Karten sind gleich hoch,
  die Discord-Karte ist getönt. **Vorschau**: alle Szenen de/en hell und dunkel neu gerendert;
  behoben wurden abgeschnittene Dashboard-Kacheln, ungleiche Kontaktkarten, aus dem Panel laufende
  Kassen-Beschriftungen, die über den Kartenrand laufende Speisekartenzeile im Restaurant, der
  nicht zentrierte Projekt-Leerzustand, schmale Galerie-Karten, der Kalender-Umschalter und
  Therapie-Zahlen mit Punkt statt Komma. Belege: Szenen `documentation`, `documentation-overview`,
  `documentation-releases`, `documentation-community`, `dashboard`, `contacts`, `pos`,
  Aus dem Bilderdurchsehen dazugekommen: Warenkorb-Zeile der Kasse ohne Umbruch (feste Textspalte), Bon-Journal der Schnellkasse in voller Breite mit festen Spalten, Detailkarten von Einkauf und Benutzern in Fensterbreite, Rollenbeschreibungen der Systemrollen aus dem Katalog, Menüband des Texteditors 26 Punkte höher (Suchen/Ersetzen lag auf den Gruppenbeschriftungen), Schließen-Knopf der Schublade mit Innenabstand. Belege: `docs/artifacts/gui-parity/r124-*.png` (36 Bilder, de hell und dunkel — Handbuch, Übersicht, Versionen, Community, Dashboard, Kontakte, Kasse, Kassenbon, Speisekarte, Projekte, Galerie, Kalender, Therapie, Bestellung, Benutzer, Bon-Journal, Schublade, Editor). Gates: `cargo fmt --all -- --check`, Clippy `-p socdof-ui --all-targets -D warnings`, `cargo test -p socdof-ui --lib` 525, `--test phone` 17, `--test visual` 2; Erwartungen für die gewollten Layoutänderungen einmal bewusst neu erzeugt und danach ohne Update grün.
- **Erledigt (2026-12-11, Runde 123)**: Der **App Store** hat die sechs Kategorie-Chips der Vorlage
  plus „Alle Kategorien“, die zusammen mit Status-Chip und Suche filtern, und der Klick auf eine Karte
  öffnet die Detailansicht (`selectedAppDetail`) mit Kopfbändchen, Beschreibung, Zahlungsoptionen für
  finanzielle Module, Schlagwörtern, System- und Offline-Hinweis sowie der Fußzeile mit Status,
  „Öffnen“ und Aktivieren; Escape und Kreuz führen zurück. Die Karten jeder Rasterzeile enden auf
  derselben Höhe, auch wenn die Tags umbrechen. Das **Handbuch** hat die Registerkarte „Community“
  (Projekt-Panel, GitHub- und Discord-Karte); `crates/ui/src/link.rs` öffnet nur `http(s)`-Adressen im
  Systembrowser und meldet einen Fehlschlag, statt zu paniken. Belege: Vorschau-Szenen
  `app-store-detail` und `documentation-community`, Tests `clicking_a_card_opens_the_detail_and_escape_closes_it`,
  `category_chips_split_the_catalogue_into_six_groups`,
  `the_community_tab_paints_the_project_and_both_link_cards`; `--lib` 525.
- **Erledigt (2026-12-09, Runde 114)**: Das **Restaurant** war die letzte App ohne Bild und ohne Test.
  Es folgt jetzt `RestaurantModule.tsx`: Kopfkarte mit GoBD-Chip, drei live gemessenen Kennzahlen
  (offene Tische, in der Küche, Umsatz) und den Aktionen „Z-Bon / Tagesabschluss“ und „Neues Gericht“,
  vier Tabs mit Zählern, Bereichs-Chips über einem Tischkachelraster (Statuspunkt, Plätze, Positionen,
  offene Summe), Schnellauswahl mit Suche und Kategorie-Chips, Bon-Panel mit Mengenregler und
  Anmerkungsfeld, Küchenmonitor, Speisekarte mit Verfügbar-Umschalter und Verlauf mit Belegnummern.
  Sechs Fehler fielen beim Ansehen der gerenderten Bilder und im Telefon-Test auf und sind behoben:
  die Kennzahlen im Kopf, die Gericht-Kacheln (Text und Preis überlappten), die KDS-Karten (ein `Grid`
  presste die Gerichtnamen in eine Buchstabensäule), die Kachelbreite (aus der Grid-Zelle statt aus dem
  Abschnitt gelesen, daher nur 90–110 px breit), der zu breite Feldbereich im Gericht-Dialog und die
  Dialogbreite auf einem 360-px-Blatt. Der Klicktest
  `pointer_flow_switches_tabs_filters_and_edits_record` fährt die App gegen einen echten `Store` durch
  (Filter, Tabs, Tischwahl, Küche senden, Z-Bon, Gericht anlegen/bearbeiten/löschen, Storno,
  Abrechnung, Suche) und wird ohne `insert_restaurant_menu_item` rot. Belege
  `docs/artifacts/gui-parity/r114-{light,dark}-de-restaurant{-kitchen,-menu,-dish,-billing}.png`
  sowie `r114-light-{fr,es}-restaurant.png`.
- **Offen (Restaurant)**: Bon-Druck und echte TSE fehlen wie bei der Kasse; das Personenteilen rechnet
  nur den Betrag je Person, die Vorlage zeigt je Person eigene Posten.

### Runde 120 – alle 968 Vorschaubilder durchgesehen

Die Vorschau wurde mit der Release-Fassung neu erzeugt (rund 2,5 s je Bild statt 13 s) und in
Kontaktbögen sowie einzeln geprüft: alle deutschsprachigen Bildschirme, dazu Englisch, Französisch
und Spanisch in hell und dunkel. Befunde und Behebungen:

- **Kennzahlenkarten (Flotte, Einkauf, Berichte)**: ein langer Wert („3 Vehicles“) verbreiterte die
  letzte Karte über die Seite. Label und Wert halten jetzt den Kartenplatz und werden gekürzt.
- **Dashboard**: die fünfte Kennzahl stand allein in einer zweiten Reihe (auto-fit rechnete mit
  210 pt und verfehlte die fünfte Spalte um vier Punkte). Mit 200 pt stehen alle fünf in einer
  Reihe, lange Namen brechen im 32-pt-Labelplatz um statt mit Auslassungspunkten zu enden.
- **Kalender**: die Werkzeugleiste reservierte 400 pt für Statusfilter und zwei Aktionen (vier
  Punkte zu wenig), sodass „Alle Status“ und „Neuer Termin“ in die nächste Zeile rutschten. 440 pt
  halten sie neben dem Suchfeld.
- **Therapie**: die Klientenliste war ein kleines `Grid` in der Ecke; sie füllt die Karte.
- **Schnellkasse · Statistik**: die Zahlungsarten standen 46 pt auseinander; jetzt eine Liste.
- **Rechnung**: die grüne E-Rechnungs-Karte übernimmt die Breite der Kundenkarte und endet mit dem
  Formular statt 16 pt weiter rechts.
- **Textwerk**: Gruppenunterschriften überlappten („Paragraph“ über „Styles“, „Editing“ über
  „Undo“), die Beschriftungen von Suchen/Ersetzen berührten ihre Symbole, und rechts blieb ein
  weißer Streifen neben dem Band. Die Unterschriften folgen jetzt ihren Gruppen, das Band und die
  Seite füllen den sichtbaren Fensterinhalt.

Prüfläufe: `cargo fmt --all`, Clippy `-p socdof-ui --all-targets -- -D warnings`, `--lib`,
`--test visual` mit neu erzeugten Erwartungsbildern, Release-Vorschau-Render.

### Runde 121 – die drei offenen Punkte geschlossen

- **Restaurant-Abrechnung**: `components::modal_scrim` legt einen dunklen Schleier zwischen Seite
  und Dialog (Hintergrund-Ebene, nach der Seite gezeichnet). Alle Restaurant-Dialoge nutzen ihn
  ebenso wie `components::modal`, damit der Bon nicht mehr durch den Dialog scheint.
- **Tabellenblatt**: die Spalten teilten sich nicht die Breite (92 pt fest), daher blieb rechts eine
  leere Fläche. Jetzt teilen sie die Seite (92–260 pt), und die Statuszeile trennt mit Punkten
  statt `ui.separator()` — der Trenner nahm in einer umbrechenden Zeile die volle Höhe und blieb als
  kurzer Strich unter dem Raster stehen.
- **Aufgabenansicht**: kein Layoutfehler mehr nachweisbar; der neue Test
  `renaming_a_desktop_paints_the_name_once` zählt die gezeichneten Namen und schlägt fehl, wenn der
  alte Name zusätzlich unter dem Eingabefeld erscheint (Gegenprobe ausgeführt und zurückgenommen).

Prüfläufe: `cargo fmt --all -- --check`, Clippy `-p socdof-ui --all-targets -- -D warnings`,
`--lib` 518, `--test visual` mit neu erzeugten Erwartungsbildern, Release-Vorschau-Render.

Nachtrag: Auch Flottenformulare, Kontakte-Sammelanlage, Kontakte-Import, Lagerjournal-Formular nutzen
jetzt den Schleier. Der Vorschau-Rasterizer nahm Pixel mit einer Toleranz von -0,0001 an, dadurch
zeichneten beide Dreiecke eines Vierecks die Pixel auf ihrer gemeinsamen Diagonale und blendeten
zweimal — eine gestrichelte dunkle Linie über jedem großen halbtransparenten Feld
(Fensterschatten, Schleier). Der Test ist jetzt streng mit Top-Left-Regel, die Dreiecke werden
vorher gegen den Uhrzeigersinn gewickelt. Alle Bilder werden dafür neu erzeugt.

## Abweichungen der nativen Oberfläche (Runde 129)

Beim ersten echten Durchlauf am Rechner fielen sechs Bedienfehler auf, die jetzt behoben sind: kein
Konsolenfenster beim Start, kein selbsttätig geöffnetes Handbuch, die Schließen-Rückfrage liegt vor dem
Fenster statt dahinter, ein Klick öffnet ein Desktop-Symbol (statt Doppelklick), Escape verlässt den Desktop
nicht mehr, und das native Schließen der App fragt nach. Damit weicht die Rust-Edition bewusst von der
Vorlage ab (dort: Doppelklick, Escape verlässt den Desktop, kein Nachfragen): Die Abweichungen sind mit den
Tests `the_desktop_prompt_paints_above_the_window_layer`, der Wiederherstellungsprüfung des Handbuchs und den
530 Tests der Oberfläche belegt.

## Runde 130: vier Punkte aus dem Live-Test

Schließen über das Fensterkreuz fragt nach und beendet anschließend den Prozess vollständig (am laufenden
Programm geprüft); nach dem Passwort erscheint eine Ladekarte bis zum fertigen Desktop; der Hinweis beim
Überspringen der Einrichtung nennt jetzt klar die Folgen; und das Symbolraster steht mit 8 Punkten Abstand in
beiden Richtungen, mit dem App Store fest an zweiter Stelle (vorher fehlte das Symbol ganz). Abweichungen zur
Vorlage: Enter bestätigt die Schließen-Rückfrage, und die Ladekarte bleibt rund 900 ms stehen.

## Runde 131: die zweite Spalte des Dashboards

`Dashboard.tsx` stellt die letzten Rechnungen und die letzten Lagerbuchungen nebeneinander. Die Rust-Edition
hatte nur die Rechnungskarte, über die volle Breite. Neu: `DashboardData::recent_moves` wird in `gallery.rs`
und `crates/web/src/lib.rs` aus `Store::list_stock_journal_entries()` gefüllt, `stock_moves_card` zeichnet die
vier neuesten Zeilen (Produkt, Strecke, Menge mit Vorzeichen, Datum), den Leerzustand und die Fußzeile
„Wareneingang buchen“. Ab 760 Punkten stehen beide Karten in einer Zeile, jede Liste wird auf die Höhe der längeren aufgefüllt
(Rechnungszeile 86, Lagerzeile 48 Punkte), damit die Fußzeilen bündig sind; darunter stapeln sie wie unter
dem `md`-Haltepunkt der Vorlage. Belegt mit den Tests
`stock_moves_card_lists_the_latest_bookings`, `stock_moves_card_shows_its_empty_state` und
`moves_are_limited_to_the_newest_rows`.

## Runde 132: Status-Icons der KPI-Fußzeilen

Die Fußzeilen der fünf Kennzahlkarten tragen jetzt alle Marken der Vorlage: Häkchen-Kreis vor „bezahlt“, Kassenbon
vor den Kassenvorgängen und der Rosé-Punkt vor „unter Minimum“ — der Punkt fehlte bisher ganz, die Produktkarte
zeigte bei niedrigem Bestand gar keine Marke. Die Edition zeichnet den Punkt still, die Vorlage lässt ihn pulsieren
(bewusste Abweichung). Höhe, Breite und Abstand der Marke bleiben unverändert, deshalb ändert sich kein Kartenmaß.
Belege: Tests `the_kpi_footers_show_their_status_marks` und
`the_kpi_footer_marks_are_aligned_and_keep_the_row_single_line`, Bilder `r132-dashboard-*`.

Der spanische Hinweis der Produktkarte war bei 1200 Punkten Breite abgeschnitten („por debajo del mínimo“).
Er lautet jetzt „bajo el mínimo“; der Katalog bleibt bei 3.628 Schlüsseln, weil der Wert geändert und kein
Schlüssel ergänzt wurde. Die Goldens wurden danach neu gesegnet.

## Runde 133: Gruppen und Treffer-Marke in der Suche

Die Spotlight-Palette gliedert ihre Treffer jetzt in drei Blöcke mit Überschrift, wie die Vorlage ihre Liste
(`CommandPalette.tsx`): **Apps** (die Kacheln der App-Leiste und jeder Befehl, der eine App öffnet),
**Aktionen** (Neu-Aktionen, danach die Systembefehle) und **Daten** (Kontakte, Artikel, Rechnungen — erst ab
zwei Zeichen). Ein leerer Block zeigt keine Überschrift. Die Überschriften zählen nicht mit: die Tastaturauswahl
läuft weiter über eine flache Liste, ein Überschriftenindex kann nie ausgewählt werden. Im Titel markiert die
Akzentfarbe den Treffer; beim ausgewählten Eintrag bleibt der Treffer weiß und der Rest des Titels wird leicht
abgedunkelt. Markiert wird nur ein zusammenhängender Treffer ohne Rücksicht auf Groß- und Kleinschreibung; passt
der Titel nicht mehr in die Zeile, fällt er auf die gekürzte Form ohne Markierung zurück, damit die Markierung
keine Zeile verbreitert. Drei neue Texte in de/en/fr/es, Katalog 3.631. Beleg: Test
`palette_titles_mark_the_matched_part_of_the_query`, Bilder `r133-palette-*` (auch mit Suchbegriff).

## Runde 134: 150 Prozent Schriftgröße in der Speichern-Strecke

Der Schriftregler endet bei 130 Prozent; 150 Prozent entstehen durch eine äußere Vergrößerung des Rechners. Der
Vorschau-Lauf kann das jetzt nachstellen: `SOCDOF_PREVIEW_TEXT_SCALE=1.5` setzt
`GalleryState::text_scale_override`, und `theme::text_scale` meldet die gerade wirksame Größe, damit Zeilen mit
festen Zellen mit ihrem Text wachsen können.

Drei Stellen waren betroffen und sind behoben. Das Suchfeld der Einstellungen hatte feste 220 Punkte und schnitt
seinen Platzhalter ab; es nimmt seine Breite jetzt aus dem gemessenen Hinweistext (plus Feldpolster und einem
Abstand) und bleibt in der Karte. Bei 100 Prozent gewinnt weiterhin die Referenzbreite, es verschiebt sich nichts.
`field_row` stapelt seine Felder, wenn der Hinweis einer Spalte bei der aktuellen Textgröße nicht mehr in die
Spalte passt; bei 100 Prozent passt jeder Hinweis, die Referenzspalten bleiben unverändert. Die Beschreibung im
Support-Hinweis reservierte feste 224 Punkte für die beiden Knöpfe und lief darunter — auch bei 100 Prozent, wo der
Knopf das Satzende verdeckte; der Platz wird jetzt aus den beiden Beschriftungen gemessen. In der
Rechnungsposition wachsen die Zahlenspalten mit der Textgröße (`position_table`), damit der Platzhalter des
Einzelpreises bei 150 Prozent ganz bleibt; bei Faktor 1 kommen exakt die Referenzbreiten heraus, und eine Karte, die
zu schmal für die Beschreibung ist, stapelt die Zeilen.

Belege: Tests `the_search_field_grows_with_its_hint_above_the_default_size`,
`the_position_columns_grow_with_the_text_size`, `the_text_scale_reports_the_size_in_force`; Szene
`settings-general` und `invoices-form` in hell/dunkel bei 100, 130 und 150 Prozent (`r134-*`). Goldens der
Einstellungen bewusst neu gesegnet, weil die Beschreibung im Hinweis jetzt vor den Knöpfen umbricht.

## Runde 135: die Desktop-Nadel des App Stores im Browser

Die Nadel im Browser war die letzte offene Lücke aus Runde 106. Der Web-Host baute sein Desktop-Raster
nur aus der Starttabelle je Konto (`desktop_icons`) und verwarf `AppStoreState::pin_request`, also
änderte ein Klick auf die Nadel nichts und `desktop_pins` blieb ungeschrieben.

Jetzt führt `WebApp::toggle_desktop_pin` die Anfrage im selben Bild aus wie die Desktop-Fassung.
Anhängen hängt den Slug an `desktop_pins` und legt die Kachel über das neue `IconGrid::push` auf die
nächste freie Zelle; Ablösen nimmt Slug und Kachel über `IconGrid::remove` weg, samt Versteckt-Marke,
damit ein späteres Anhängen wieder eine saubere Kachel bekommt. Die Liste geht über `save_desktop_state`
in `DesktopLayout::desktop_pins`; beim Anmelden baut der Host das Raster aus den gespeicherten Slugs
(Reihenfolge = Lesereihenfolge), ohne gespeicherte Liste weiter aus der Starttabelle. Verborgene Kacheln
und gezogene Zellen bleiben erhalten: das neue Raster entsteht über der alten Liste, danach werden
Versteckt-Marken und gespeicherte Zellen zurückgesetzt.

Test `a_pinned_tile_lands_on_the_next_free_cell_and_leaves_cleanly`: Anhängen landet auf der nächsten
Zelle, ein zweites Anhängen ändert nichts, Ablösen lässt keine verborgene Marke zurück, und die nächste
Nadel nutzt die frei gewordene Zelle. Keine neuen Texte, Katalog 3.631.

### Prüfstand: Browser-Build hier nicht baubar, Host-Pfad per Test belegt

Das wasm-Ziel lässt sich installieren (`rustup target add wasm32-unknown-unknown`), und Trunk 0.22.2 ist
vorhanden. `cargo check -p socdof-web --target wasm32-unknown-unknown` bricht trotzdem in `sqlite-wasm-rs`
ab: dessen Build-Skript ruft `clang` für eine C-Datei auf, und auf diesem Rechner gibt es kein Clang
(geprüft: `PATH`, `C:\msys64\clang64\bin`, `C:\Program Files\LLVM`). Der Browser-Bundle ist hier also nicht
baubar, und ein Klick auf die Nadel im Browser ist von hier aus nicht möglich.

Deshalb liegt die Pin-Logik jetzt in `crates/web/src/desktop_pins.rs`, ohne Browser-API: `slugs` (sichtbare
Reihenfolge), `toggled` (anhängen/ablösen), `grid`/`grid_for` (Raster aus Slugs, unbekannte Slugs und
abgeschaltete Module fallen raus), `apply` (Raster neu bauen, Versteckt-Marken und Zellen zurücklegen),
`store` (Reihenfolge nach `DesktopLayout::desktop_pins`). Der Host in `lib.rs` ruft nur noch diese
Funktionen auf.

`crates/web/tests/desktop_pins.rs` bindet das Modul mit `#[path = "../src/desktop_pins.rs"]` ein und fährt
den ganzen Host-Pfad gegen einen echten SQLite-Store: Modul anheften, Layout wie `save_desktop_state`
speichern (Pin-Liste, verborgene Kacheln, Zellen), neu anmelden und wieder aufbauen — Kachel wieder da,
verborgene Kachel weiter verborgen, gezogene Kachel auf ihrer Zelle, Reihenfolge unverändert; Ablösen
bringt die Startreihenfolge zurück, eine leer gespeicherte Liste bleibt leer. Zweiter Test: leerer Desktop
und ein Slug ohne Modul. Gegenprobe: mit `store`, das `None` schreibt, schlagen beide Tests fehl
(zurückgebaut).

Gates: `cargo fmt --all -- --check`, Clippy `-D warnings` für `socdof-ui --all-targets` und
`socdof-web --all-targets`, `--lib` 543, `cargo test -p socdof-web --test desktop_pins` (2 grün).

Restrisiko: Browser-Build und echter Klick auf die Nadel samt Seiten-Reload sind hier nicht gelaufen. Der
Test belegt Host-Logik und Speicher-Rundlauf, nicht den wasm-Build, die Trefferfläche der Nadel oder den
Browser-Reload selbst.

Runde 192 ist fertig: Serienbestellungen sind im Browser hell und dunkel komplett belegt; die Galerie ist im Web-Build repariert (echte Komponentengalerie über eigenen `GalleryState`, „Desktop öffnen“ führt zurück); die Leerzustände Studio und Benutzer sind hell und dunkel belegt. Die neue Funktion sind **Serienangebote** (wiederkehrende Angebote aus einer Vorlage, analog zu Serienrechnungen und Serienbestellungen): Schema v36, 18 neue Sprachschlüssel, Katalog 4154, Belege `r192-27..44` hell und dunkel, 0 JS-Ausnahmen. Offen: native Sichtprüfung und der „Öffnen“-Knopf im App Store, der im Web-Host noch nicht ausgewertet wird.

Runde 193 ist fertig: Der „Öffnen“-Knopf im App Store wirkt jetzt auch im Web-Host (`open_request` öffnet die App wie die Desktop-Kachel; die Benutzeransicht ist hell und dunkel über diesen Knopf belegt). Die neue Funktion ist die **Inventur** im Lager: „Inventur zählen“ mit Zeile je Artikel, Live-Differenz und „Inventur buchen“; Fehlbestand wird als Inventurverlust, Überschuss als Lieferantenzugang atomar in einer Transaktion gebucht, Beleg `Inventur {Datum}`. 13 neue Sprachschlüssel, Katalog 4167, Belege `r193-01..19` hell und dunkel, 0 JS-Ausnahmen. Offen: native Sichtprüfung und `folder_request` („Desktop-Ordner“) im Web-Host.

Runde 194 ist fertig: Der „Desktop-Ordner“-Knopf je App-Paket wirkt jetzt auch im Web-Host (`folder_request` legt den Ordner mit allen Paketmodulen auf die nächste freie Desktop-Zelle, Name aus `bundle.folder_key`, Speicherung in `DesktopLayout::folders`; nach Neuladen kommt der Ordner zurück), Belege `r194-01..08` hell/dunkel, 2 neue native Web-Tests. Die neue Funktion sind **Serientermine** im Kalender: aus einer Vorlage mit Bezeichnung, nächstem Datum und Rhythmus (wöchentlich/monatlich/vierteljährlich/jährlich), Liste mit Fällige erzeugen (höchstens 24 Perioden, Kollisionen werden übersprungen), Jetzt erzeugen, Pausieren/Fortsetzen und Löschen mit Rückfrage; Schema v37 (`recurring_appointments`), 21 neue Sprachschlüssel, Katalog 4167, Kalender-Goldens erneuert, UI-Lib 666, Bildvergleiche 2/2. Belege `r194-09..26` hell und dunkel mit echten Klicks, 0 JS-Ausnahmen, `cargo test -p socdof-web` 4 grün. Offen bleiben nur die manuellen nativen Sichtprüfungen am echten Fenster.
