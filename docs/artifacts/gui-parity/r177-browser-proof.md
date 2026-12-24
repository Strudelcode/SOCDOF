# Runde 177 — Browser-Belege „Verlauf“ in der Kontakt-Detailansicht

Aufgenommen am 24.12.2026 mit dem Release-Build (`trunk build --release`) in der
Freebuff-Vorschau (Chromium, Fenster 1024 × 659, Sprache Deutsch). Die Fixture-Snapshots lagen
außerhalb des Repositorys in `/tmp` und wurden nur für die Aufnahmen in die IndexedDB des
Browsers gespielt; sie sind nicht Teil des Commits.

## Motive

| Datei | Inhalt |
|---|---|
| `r177-history-data-light.png` | Kontaktdetail „Alpenblick GmbH“, Verlauf oben: vier Kennzahlen (Gesamtumsatz `476,00 €`, Offene Beträge `654,50 €`, Anzahl Rechnungen `4`, Letzte Aktivität `14.12.2026`) und die ersten vier Zeilen (Fahrt, Rechnung, Fahrt, Angebot) mit „In Liste zeigen“ |
| `r177-history-rows-light.png` | gleicher Verlauf, unterer Ausschnitt: alle sieben Zeilen mit Status `Dienstfahrt`, `Entwurf`, `Offen`, `Bezahlt`, `Überfällig` |
| `r177-history-data-dark.png` | Verlauf oben im dunklen Design |
| `r177-history-rows-dark.png` | Verlauf unten im dunklen Design, alle sieben Zeilen |
| `r177-history-empty-light.png` | Kontakt „Aaa Leer KG“ ohne Einträge, hell: Kennzahlen `0,00 €`, `0,00 €`, `0`, `–` und der leere Zustand „Noch keine Aktivität“ |
| `r177-history-empty-dark.png` | derselbe leere Zustand im dunklen Design |
| `r177-history-list-light.png` | nach Klick auf „In Liste zeigen“ beim Angebot: Fenster „Rechnungen“, Reiter „Angebote“, Suchfeld mit `ANG/2026/0001`, gefilterte Liste mit genau diesem Angebot |
| `r177-history-open-light.png` | nach Klick auf die Rechnungszeile `INV/2026/0004`: Fenster „Rechnungen“ zeigt das Rechnungsdetail dieser Rechnung |

## Was im Browser wirklich belegt ist

- **Darstellung hell und dunkel:** Verlauf, Kennzahlen und Zeilen sind in beiden Designs lesbar;
  die Kennzahlen stehen im Browser auf ihren Endwerten (`476,00 €`, `654,50 €`, `4`,
  `14.12.2026`), die Zeilen sind absteigend nach Datum sortiert (14.12., 08.12., 08.12., 06.12.,
  05.12., 23.11., 20.10.). Bei Datumsgleichstand steht die Rechnung vor der Fahrt.
- **Klick auf eine Zeile öffnet den Datensatz:** Klick auf die Zeile `INV/2026/0004` hat das
  Rechnungsdetail im Fenster „Rechnungen“ geöffnet (`r177-history-open-light.png`).
- **Knopf „In Liste zeigen“ mit Suchtext:** Klick beim Angebot `ANG/2026/0001` hat das Fenster
  „Rechnungen“ auf den Reiter „Angebote“ mit Suchtext `ANG/2026/0001` und der passenden
  Einzeltrefferliste geöffnet (`r177-history-list-light.png`).
- **Leerer Zustand:** Kontakt ohne Einträge zeigt Nullwerte, `–` bei der letzten Aktivität und den
  Hinweis „Noch keine Aktivität“ (`r177-history-empty-*.png`).

## Was nur per Test belegt ist (nicht im Browser gesehen)

- **Enter öffnet die Zeile:** durch UI-Test
  `history_rows_open_by_enter_and_show_in_list_uses_the_search_text` abgesichert; im Browser wurde
  nur der Mausklick geprüft.
- **„In Liste zeigen“ für Rechnungen und Fahrten:** durch UI- und Galerie-Tests abgesichert; im
  Browser wurde der Weg für das Angebot belegt (`r177-history-list-light.png`).
- **Hochzählen der Kennzahlen:** die Bewegung ist per UI-Test und Reduced-Motion-Pfad abgesichert;
  die Browser-Bilder zeigen den Endzustand. Ein Zwischenbild wurde nicht aufgenommen.
- **Navigation in der nativen Desktop-Hülle:** Die Web-Fassung hat einen eigenen Host
  (`crates/web/src/lib.rs`); dort wurde die Aktion `ContactHistoryAction` nach der ersten
  Browser-Prüfung ergänzt und erneut gebaut. Der native Desktop-Pfad läuft über
  `crates/ui/src/gallery.rs` und ist per UI-Test abgesichert, am echten Fenster aber nicht
  gesichtet.
- **Sichtprüfung am echten Fenster** (natives Desktop-Fenster, 1440 × 900): offen; die Aufnahmen
  entstanden in der Vorschau bei 1024 × 659.
