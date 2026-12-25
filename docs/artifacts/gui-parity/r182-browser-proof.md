# Runde 182 — Browser-Belege: Projekte-Kopfzeile, gemeinsame Leerzustände und Badges

Geprüft am 2026-12-25 im Release-Web-Build (`trunk build --release`, Port 3001) bei
1024 × 659 mit echten Mausklicks und Tastendrücken. Hell: frisches Konto über die
Einrichtung angelegt (Deutsch, Darstellung Hell, `Produkte` angehakt; Projekte und
Einkauf im App Store aktiviert und angeheftet). Dunkel: dasselbe Konto über den
Taskbar-Knopf umgeschaltet (`theme` = `dark`, Vorliebe gespeichert) sowie der Lauf
aus demselben Build. Zustand und Kacheln kamen aus
`window.wasmBindings.socdof_parity()`. In den Läufen: **0 JS-Ausnahmen** (Konsole
nur mit Browser-Warnungen und einem 404 für eine statische Ressource).

## Punkt 1 — Projekte-Kopfzeile und gemeinsame Leerzustände

`projects.rs` zeichnet die Kopfkarte jetzt mit `module_header_with_actions`: Chip
„Portfolio & Abrechnung“ (`projects_badge`) und die Aktion „Neues Projekt“ (immer)
sowie „Aufgabe hinzufügen“ (Kanban, sobald Projekte existieren). Die doppelten
Anlegen-Knöpfe in der Portfolio-/Kanban-Zeile sind entfernt. Der leere Portfolio-Zustand
nutzt `components::empty_state` mit Symbol, Titel, Hinweis und CTA „+ Erstes Projekt
anlegen“; Einkauf nutzt denselben Leerzustand mit `purchases_empty_hint`.

| Schritt | Aktion | Beobachtung hell | Beobachtung dunkel | Beleg |
|---|---|---|---|---|
| Projekte-Kopf | Kachel **Projekte** öffnen | Chip „Portfolio & Abrechnung“, „Neues Projekt“, „Zurück“ | gleich | `r182-projects-header-light.png`, `r182-projects-header-dark.png` |
| Portfolio leer | im Fenster nach unten scrollen | gemeinsames Symbol `∅`, „Keine Projekte vorhanden“, Hinweis und „+ Erstes Projekt anlegen“ | gleich | `r182-projects-empty-light.png`, `r182-projects-empty-dark.png` |
| Kanban-Kopf | Reiter **Kanban** | zusätzlich „Aufgabe hinzufügen“ in der Kopfkarte, kein Doppelknopf in der Zeile | gleich | `r182-projects-kanban-light.png`, `r182-projects-kanban-dark.png` |
| Formular und Escape | „Neues Projekt“ klicken, dann **Escape** drücken | Formular öffnet sich; Escape schließt es, Kanban bleibt sichtbar | per Test `header_badge_and_actions_work_with_pointer_and_keyboard` | `r182-projects-form-light.png`, `r182-projects-escape-light.png` |
| Einkauf leer | Kachel **Einkauf** öffnen, leicht scrollen | gemeinsames Symbol `∅`, „Noch keine Bestellungen“, Hinweis „Lege die erste Bestellung an, um Positionen und Wareneingang zu nutzen.“ | gleich | `r182-purchases-empty-light.png`, `r182-purchases-empty-dark.png` |

## Punkt 2 — Gleiche Rückmeldung nach dem Speichern

Projekte, Flotte und App Store zeichnen Erfolg als `badge` (Tone::Success) und Fehler
als `badge` (Tone::Danger) wie Kontakte, Rechnungen, Produkte und die übrigen Module.

| Schritt | Aktion | Beobachtung hell | Beobachtung dunkel | Beleg |
|---|---|---|---|---|
| Projekt speichern | „Neues Projekt“ klicken, Projektname tippen, **Speichern** klicken | grünes Badge „Projekt gespeichert.“ über den Tabs; Projektkarte „Website“ erscheint | grünes Badge „Projekt gespeichert.“ sichtbar | `r182-projects-saved-light.png`, `r182-projects-saved-dark.png` |
| App Store | Projekt im App Store **Aktivieren** | grünes Badge „Modul aktiviert.“ über der Liste | grünes Badge „Modul aktiviert.“ | `r182-appstore-badge-light.png`, `r182-appstore-badge-dark.png` |

Hinweis: Der Klick auf „Speichern“ brauchte im Browser zwei Klicks (Fokus, dann
Aktion); die Eingabe des Projektnamens erfolgte mit echten Tastendrücken, Escape wurde
mit echten Tastendrücken geprüft. Der Fokusweg Tab → Enter → Formular → Escape ist
zusätzlich im UI-Test `header_badge_and_actions_work_with_pointer_and_keyboard` mit
synthetischen Tastenereignissen geprüft; Punkte und Badge-Flächen prüft
`saved_message_is_a_success_badge_and_errors_use_a_danger_badge`.

## Ergebnis

- Projekte-Kopfzeile mit Chip und Aktionen sowie der gemeinsame Leerzustand in Projekte
  und Einkauf sind im Web-Build hell und dunkel belegt.
- Speicher- und Aktions-Rückmeldungen erscheinen in Projekte und App Store als grünes
  Badge; der Code stellt Flotte und Fehlerfälle auf dasselbe Muster um.
- 0 JS-Ausnahmen; die Sichtprüfung am echten nativen Fenster bleibt offen.
