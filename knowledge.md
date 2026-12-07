<!-- freebuff-status-regeln -->
## Statusdatei pflegen (wichtig, immer)

Halte im Projektordner die Datei `STATUS.md` IMMER aktuell, damit der Nutzer in einem Statusfenster mitlesen kann.
Schreibe in einfacher, normaler Sprache. Keine Dateipfade, keine Terminal-Befehle, kein Fachjargon.
Aktualisiere die Datei vor und nach jedem Arbeitsschritt, nicht nur nach großen Blöcken.

Format genau so:

# Projekt: <Name des Projekts>

## Hauptthema
<das große Thema, an dem gerade gearbeitet wird, zum Beispiel "Umbau der Praxis-App">

## Gerade dran
<ein bis zwei Sätze: was gerade konkret passiert, zum Beispiel "Ich baue den Tab Fahrten mit der Liste aller Fahrten.">

## Unterpunkte
- [x] Erledigter kleiner Schritt
- [~] Kleiner Schritt, an dem ich gerade arbeite
- [ ] Noch offener kleiner Schritt
(immer die Schritte des aktuellen Hauptthemas, höchstens 8)

## Aufgaben
- [x] Erledigte Aufgabe
- [~] Aufgabe, an der ich gerade arbeite
- [ ] Noch offene Aufgabe

## Stand
<kurze Zusammenfassung, wie weit das Projekt ist und was als Nächstes kommt>

## Verlauf
- <Uhrzeit> <was gerade passiert ist, in einem Satz>
(neueste Einträge oben, höchstens 15 Einträge behalten)

## Aufgaben aus TODO.md

Die offenen Aufgaben stehen zusätzlich in `TODO.md` im Projektordner. Das Statusfenster liest beide
Dateien und zeigt die Aufgaben zusammen an. Wer eine Aufgabe erledigt, hakt sie in `TODO.md` und in
`STATUS.md` ab, damit beide gleich bleiben.

## Statusfenster

Das Statusfenster im Ordner `freebuff-status/` zeigt genau diese Abschnitte: Hauptthema, Gerade dran,
Unterpunkte, Aufgaben mit Fortschritt, Stand und Verlauf. Nach jeder Änderung an `STATUS.md` oder
`TODO.md` einmal `node freebuff-status/render.mjs` ausführen und die Vorschau neu laden.
