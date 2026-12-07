# Statusfenster

Ein kleines Fenster, das in normaler Sprache zeigt, woran gerade gearbeitet wird:
Gerade dran, Aufgaben mit Fortschritt, Stand und Verlauf. Die Inhalte kommen aus der
`STATUS.md` im Projektordner.

## Benutzen

1. Status einlesen (schreibt die fertige Seite neu):

   ```bash
   node freebuff-status/render.mjs
   ```

2. Danach `freebuff-status/index.html` im Browser öffnen (oder in Freebuff die Vorschau
   neu laden).

Immer wenn sich die `STATUS.md` ändert, Schritt 1 wiederholen und die Seite neu laden.
