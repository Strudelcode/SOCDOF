# Browser-Beleg Runde 190 (2026-12-26)

Web-Build `trunk build --release`, ausgeliefert über `python3 -m http.server 3001 --directory crates/web/dist`.
Frisches Konto „Ada Tester“ (`ada190`, Passwort `Testpass123!`, Sicherheitsantwort `Fido`) über die Einrichtung angelegt (Deutsch). Viewport 1024×659. Leerzustände hell mit echten Klicks und Tastendrücken (Ctrl+K, Enter) im Web-Build geöffnet. Abschließende Prüfung mit `page.on('pageerror')` und `page.on('console')`: 0 JS-Ausnahmen.

## Teil 1 — Testlücke und Einzelbelege hell

Der Test `empty_stock_states_offer_an_action` liegt jetzt in `stock_moves::empty_state_tests` ohne Feature-Gate. `cargo test -p socdof-ui --lib -- --list` zeigt **660 Tests**, darunter `stock_moves::empty_state_tests::empty_stock_states_offer_an_action`.

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r190-lager-hell.png` | Hell, Lager (Lagerbewegungen), leer | Bilanz- und Journalkarte mit „Noch keine Bestände…“ / Leerzustand und Aktion **Bewegung erfassen** (auf `empty_state_action`) |
| `r190-flotte-hell.png` | Hell, Fuhrpark (Fahrtenbuch), leer | „Noch keine Fahrten“ mit Aktion **Fahrt hinzufügen** |
| `r190-support-hell.png` | Hell, Support, leer | „Noch keine Tickets“ mit Aktion **Neues Ticket** |
| `r190-benutzer-hell.png` | Hell, Benutzerverwaltung | Kopf mit **Neuer Benutzer**; die Kontenliste ist nicht leer (das Konto Ada Tester existiert), der Leerzustand der Liste ist durch Tests abgedeckt |
| `r190-studio-hell.png` | Hell, SOCDOF Studio | Studio-Schublade über Ctrl+K → „Studio“ → Enter geöffnet. Das Firmenprofil ist bereits konfiguriert, daher ist der Demo-Leerzustand nicht sichtbar; seine Aktion **Beispieldaten laden** ist durch `renders_the_empty_letterhead_and_the_error_message` geprüft |
| `r190-galerie-*` | — | **Kein Beleg:** „Zur Galerie“ (Ctrl+K) führt im Web-Build auf einen leeren Desktop ohne Galerie-Inhalt; die Komponenten-Galerie ist im Web-Build nicht nutzbar. Als offener Punkt notiert |

## Teil 2 — Neue Funktion: Serienrechnungen

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r190-serien-leer-hell.png` | Hell, Rechnungen → **Serienrechnungen**, leer | Neuer Toolbar-Knopf **Serienrechnungen**, Hinweis, Leerzustand „Noch keine Serienrechnungen“ mit Aktion **Erste Serie anlegen** und Knopf **Fällige erzeugen** |

Der vollständige Ablauf (Serie aus einer Vorlage-Rechnung anlegen, fällige Rechnung erzeugen und nächste Ausführung fortschreiben, pausieren/fortsetzen, löschen, erzeugte Rechnung bleibt erhalten) ist durch den UI-Test `recurring_schedules_create_invoices_pause_and_delete` und die Core-Tests in `store::recurring_invoices::tests` abgesichert. Im Browser war im frischen Konto keine Vorlage-Rechnung vorhanden; deshalb ist nur der leere Serien-Bildschirm belegt, nicht das ausgefüllte Formular.

## Ablauf

1. Frisches Konto über die Einrichtung angelegt (Sprache Deutsch, Firma/Anschrift, Passwort, Sicherheitsantwort `Fido`, Konto erstellen, Anmeldung).
2. **Lager** vom Desktop geöffnet, im Fenster gescrollt: Leerzustand mit **Bewegung erfassen**.
3. Im App Store **Fuhrpark** und **Support** aktiviert und angeheftet, Seite neu geladen. **Fuhrpark** vom Desktop geöffnet (gescrollt: **Fahrt hinzufügen**), **Support** vom Desktop geöffnet (**Neues Ticket**).
4. **Studio** per Ctrl+K, Eingabe „Studio“, Enter geöffnet.
5. **Benutzerverwaltung** über das Profil-Symbol/Modul geöffnet.
6. **Rechnungen** vom Desktop geöffnet, **Serienrechnungen** geklickt: leerer Zustand mit **Erste Serie anlegen** und **Fällige erzeugen** (hell).
7. Abschließende Prüfung mit `page.on('pageerror')` und `page.on('console')` nach Neuladen: 0 `pageerror`-Ereignisse, 0 `console.error`-Meldungen.

## Offen / nicht im Browser belegt

- **Galerie** (Komponenten-Galerie) ist im Web-Build nicht erreichbar; „Zur Galerie“ zeigt einen leeren Desktop.
- **Studio**-Leerzustand und **Benutzer**-Leerzustand sind im Beleg nicht sichtbar (Firmenprofil konfiguriert bzw. ein Konto vorhanden); durch Tests abgedeckt.
- **Serienrechnungen**: vollständiger Anlegen/Ausführen/Aktionen-Ablauf nur durch Tests belegt, im Browser nur der leere Bildschirm.
- Native Sichtprüfung am echten Fenster bleibt offen.

## Konsole

0 JS-Ausnahmen (`pageerror`: 0, `console.error`: 0). Der Browser-Standardabruf `/favicon.ico` liefert wie in den Vorrunden 404 (kein JS-Fehler).
