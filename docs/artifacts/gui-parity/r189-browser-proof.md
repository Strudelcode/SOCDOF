# Browser-Beleg Runde 189 (2026-12-26)

Web-Build `trunk build --release`, ausgeliefert über `python3 -m http.server 3001 --directory crates/web/dist`.
Frisches Konto „Ada Tester“ (`ada189`, Passwort `Testpass123!`, Sicherheitsantwort `Fido`) über die Einrichtung angelegt (Deutsch). Viewport 1024×659. Alle Belege mit echten Klicks, Mausbewegungen und Tastendrücken (Tab, Enter, Control+A) aufgenommen. **Bestellungen (Einkauf)**, **Rechnungen/Angebote**, **Berichte**, **Projekte** und **Fuhrpark** wurden im App Store aktiviert; Berichte per Tastaturfokus auf das angeheftete Desktop-Symbol geöffnet (Tab ab Dashboard, Enter). **Einstellungen** vom Desktop geöffnet, links **Speicher & Backup** geklickt.

## Belege

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r189-einkauf-hell.png` | Hell, Einkauf (Bestellungen), leer | Leerzustand „Noch keine Bestellungen“ mit Aktion **Neue Bestellung anlegen** (Lücke aus R188 geschlossen) |
| `r189-angebote-hell.png` | Hell, Rechnungen → Angebote, leer | Leerzustand „Noch keine Angebote“ mit Aktion **Neues Angebot** (Lücke aus R188 geschlossen) |
| `r189-angebote-filter-hell.png` | Hell, Angebote, Suche `zzz` | Leerzustand „Keine Angebote in diesem Filter“ mit Aktion **Filter zurücksetzen** |
| `r189-angebote-reset-hell.png` | Hell, nach Klick auf **Filter zurücksetzen** | Suche geleert, wieder „Noch keine Angebote“ mit **Neues Angebot** |
| `r189-angebote-dunkel.png` | Dunkel, Angebote, leer | Gleicher Leerzustand mit Aktion **Neues Angebot** im dunklen Thema |
| `r189-berichte-hell.png` | Hell, Berichte, Jahresverlauf leer | „Keine Daten im Jahr“ mit Aktion **Aktuelles Jahr**; Zeitraum-Chips und Jahrwahl sichtbar (Lücke aus R188 geschlossen) |
| `r189-berichte-dunkel.png` | Dunkel, Berichte, Jahresverlauf leer | Gleicher Leerzustand mit Aktion **Aktuelles Jahr** |
| `r189-berichte-aktion-dunkel.png` | Dunkel, nach Klick auf **Aktuelles Jahr** | Klick ausgeführt, kein Fehler; Ansicht scrollt zum Statusbereich (aktuelles Jahr war bereits gewählt) |
| `r189-projekte-hell.png` | Hell, Projekte, leer | „Keine Projekte vorhanden“ mit Aktion **+ Erstes Projekt anlegen** auf `empty_state_action` |
| `r189-projekte-aktion-hell.png` | Hell, nach Klick auf die Aktion | Formular „Projekt bearbeiten“ geöffnet |
| `r189-einstellungen-backup-hell.png` | Hell, Einstellungen → Speicher & Backup, leer | „Noch keine Sicherung“ mit Aktion **Sicherung jetzt erstellen** |
| `r189-einstellungen-backup-dunkel.png` | Dunkel, gleicher Zustand | Gleicher Leerzustand mit Aktion im dunklen Thema |

## Ablauf

1. Frisches Konto über die Einrichtung angelegt (Deutsch, Konto erstellen, Lock-Screen mit Passwort + Enter).
2. Im App Store **Bestellungen**, **Rechnungen**, **Berichte**, **Projekte** und **Fuhrpark** aktiviert, **Rechnungen**, **Bestellungen**, **Projekte** und **Berichte** angeheftet, Seite neu geladen. Berichte per Tab-Fokus auf das angeheftete Symbol und Enter geöffnet.
3. **Einkauf** vom Desktop geöffnet, im Fenster gescrollt: Leerzustand mit **Neue Bestellung anlegen** (hell).
4. **Rechnungen** vom Desktop geöffnet, **Angebote** geklickt: leerer Zustand mit **Neues Angebot** (hell). In die Suche `zzz` getippt → **Filter zurücksetzen**; Klick setzt die Suche zurück. Danach Taskleisten-Schalter Designwechsel → dunkel, gleicher Zustand mit **Neues Angebot**.
5. **Berichte** per Tastatur (Tab, Enter) geöffnet, gescrollt: „Keine Daten im Jahr“ mit **Aktuelles Jahr** (dunkel und hell); Aktion geklickt (kein Fehler).
6. **Projekte** vom Desktop geöffnet: leerer Zustand mit **+ Erstes Projekt anlegen**, geklickt → Formular „Projekt bearbeiten“.
7. **Einstellungen** vom Desktop geöffnet, in der Seitenleiste **Speicher & Backup** geklickt, im Hauptbereich gescrollt: „Noch keine Sicherung“ mit **Sicherung jetzt erstellen** (hell und dunkel).
8. Abschließende Prüfung mit `page.on('pageerror')` und `page.on('console')` nach Neuladen und Öffnen der Einstellungen: 0 `pageerror`-Ereignisse, 0 `console.error`-Meldungen.

## Offen / nicht im Browser belegt

- **Lagerbewegungen, Flotte, Benutzer, Studio, Support, Galerie**: auf `empty_state_action` mit Aktion umgestellt (Code und Tests), in dieser Runde aber nicht einzeln im Browser belegt. Die Aktionen sind durch Render-/Aktions-Asserts abgesichert (u. a. neuer Test `empty_stock_states_offer_an_action` mit Feature `dialogs`, Studio-Test mit `studio_demo_title`).
- **Einstellungen**: nur der Backup-Leerzustand ist belegt; die übrigen umgestellten Zustände (kein aktiver Benutzer, Sicherheit, Benutzer, Rollen) sind durch die vorhandenen Einstellungs-Tests abgedeckt.
- Native Sichtprüfung am echten Fenster bleibt offen.

## Konsole

0 JS-Ausnahmen (`pageerror`: 0, `console.error`: 0). Der Browser-Standardabruf `/favicon.ico` liefert wie in den Vorrunden 404 (kein JS-Fehler).
