# Browser-Beleg Runde 188 (2026-12-26)

Web-Build `trunk build --release`, ausgeliefert über `python3 -m http.server 3001 --directory crates/web/dist`.
Frisches Konto „Ada Tester“ (`ada188`, Passwort `Testpass123!`, Sicherheitsantwort `Fido`) über die Einrichtung angelegt (Deutsch). Viewport 1024×659. Alle Belege mit echten Klicks, Mausbewegungen und Tastendrücken (Tab, Enter, Shift+Tab) aufgenommen. Für die Prüfung der Module **Gastronomie**, **Einkauf**, **Rechnungen** und **Texteditor** wurden sie im App Store aktiviert und auf den Desktop angeheftet.

## Belege

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r188-widgets-gear-focus.png` | Hell, Widgets, Tastaturfokus | Fokusring auf dem Zahnrad-Knopf der Widget-Karte (gemeinsamer Baustein `custom_control`) |
| `r188-widgets-dialog.png` | Hell, nach Enter auf dem Zahnrad | Der Anpassungsdialog öffnet sich per Tastatur |
| `r188-widgets-dialog-focus.png` | Hell, Anpassungsdialog | Fokusring im Widget-Bereich nach Tab |
| `r188-restaurant-light.png` | Hell, Gastronomie (Ansicht Tische) | Ansichtstabs, Filter-Chips und Gerichtekacheln mit gemeinsamer Optik |
| `r188-restaurant-focus.png` | Hell, Tastaturfokus | Fokusring auf dem Custom-Control-Tab **Tische** |
| `r188-restaurant-kitchen.png` | Hell, Tab + Enter auf **Küche** | Ansicht per Tastatur gewechselt, Fokusring bleibt auf dem Tab |
| `r188-restaurant-chip-focus.png` | Hell, Speisekarte | Fokusring auf dem Filter-Chip **Alle** (`custom_control`) |
| `r188-restaurant-chip-enter.png` | Hell, Tab + Enter auf **Vorspeisen** | Chip per Tastatur ausgelöst, Liste auf Vorspeisen gefiltert |
| `r188-restaurant-dark.png` | Dunkel, Speisekarte | Gleicher Fokusring und aktiver Chip im dunklen Thema |
| `r188-textwerk-focus4.png` | Dunkel, Texteditor → Textwerk | Fokusring auf dem Band-Tab **Einfügen** nach Tab |
| `r188-textwerk-enter.png` | Dunkel, Enter auf **Einfügen** | Band-Tab per Tastatur gewechselt |
| `r188-textwerk-light.png` | Hell, Textwerk | Gleicher Zustand und Fokusring im hellen Thema |
| `r188-einkauf-empty-dark2.png` | Dunkel, Einkauf (Bestellungen) | Leerzustand „Noch keine Bestellungen“ mit Aktion **Neue Bestellung anlegen** |
| `r188-einkauf-action-dark.png` | Dunkel, Klick auf die Aktion | Formular „Neue Bestellung“ geöffnet |
| `r188-rechnungen-filter-light.png` | Hell, Rechnungen, Suche `zzz` | Leerzustand „Keine Rechnungen in diesem Filter vorhanden“ mit Aktion **Filter zurücksetzen** und Fokusrahmen |
| `r188-rechnungen-reset-light.png` | Hell, nach Klick auf **Filter zurücksetzen** | Suche geleert, Leerzustand mit **Neue Rechnung**; kein Doppelklick |
| `r188-rechnungen-filter-dark.png` | Dunkel, Rechnungen, Suche `zzz` | Gleicher Leerzustand mit Aktion **Filter zurücksetzen** im dunklen Thema |

## Ablauf

1. Frisches Konto über die Einrichtung angelegt (Sprache Deutsch, Schritt 1 bis 3 per Sprache/Klicks, Sicherheitsantwort `Fido`, Konto erstellen, Anmeldung).
2. **Widgets** vom Desktop geöffnet, mit Tab auf das Zahnrad der ersten Karte getabbt (Fokusring), mit Enter den Anpassungsdialog geöffnet und wieder geschlossen.
3. Im App Store **Gastronomie**, **Texteditor**, **Bestellungen (Einkauf)** und **Rechnungen** aktiviert und auf den Desktop angeheftet, Seite neu geladen. **Gastronomie** vom Desktop geöffnet: Tab auf **Tische**, Tab + Enter auf **Küche**, Tab + Enter auf **Speisekarte**, Tab auf Chip **Alle**, Tab + Enter auf **Vorspeisen** (Liste filtert). Gleicher Zustand dunkel belegt.
4. **Texteditor** vom Desktop geöffnet, **Im Textwerk öffnen** geklickt, **Start** geklickt, Tab (Ring auf **Einfügen**) und Enter (Tab wechselt). Hell und dunkel belegt.
5. **Einkauf** vom Desktop geöffnet: Leerzustand mit **Neue Bestellung anlegen**; Klick öffnet das Formular. Dunkel belegt.
6. **Rechnungen** über die Taskleiste geöffnet: Suche `zzz` eingegeben → Leerzustand mit **Filter zurücksetzen**; Klick setzt die Suche zurück und zeigt wieder **Neue Rechnung**. Hell und dunkel belegt.
7. Abschließende Prüfung mit `page.on('pageerror')` und `page.on('console')`: 0 `pageerror`-Ereignisse und 0 `console.error`-Meldungen.

## Offen / nicht im Browser belegt

- **Berichte** (Leerzustand mit **Neu laden** / **Aktuelles Jahr**) ist in dieser Runde nicht im Browser geöffnet worden; die Aktion ist durch `empty_flow_year_shows_a_hint_instead_of_a_chart` (erwartet `reports_flow_this_year`) und `reports_reload`/`reports_flow_this_year` im Katalog abgesichert.
- **Einkauf** wurde nur im dunklen Thema belegt; der helle Zustand nutzt denselben Baustein und ist durch `filters_the_list_by_status_and_shows_the_empty_hint` (Aktion `empty_reset_filter`) mitgeprüft.
- **Angebote** (Leerzustand mit **Neues Angebot** / **Filter zurücksetzen**) ist nicht separat im Browser belegt; die Stelle nutzt denselben `empty_state_action`-Aufruf wie die Rechnungsliste.
- Native Sichtprüfung am echten Fenster bleibt offen.

## Konsole

0 JS-Ausnahmen (`pageerror`: 0, `console.error`: 0). Der Browser-Standardabruf `/favicon.ico` liefert wie in den Vorrunden 404 (kein JS-Fehler).
