# Runde 178 — Browser-Belege: Tastatur auf dem Verlauf und frische Konto-Vorlieben

Aufgenommen am 24./25.12.2026 mit dem Release-Build (`trunk build --release`) in der
Freebuff-Vorschau (Chromium, Fenster 1024 × 659, Sprache Deutsch). Die Fixture-Snapshots lagen
außerhalb des Repositorys in `/tmp` und wurden nur für die Aufnahmen in die IndexedDB des
Browsers gespielt; sie sind nicht Teil des Commits.

## 1. Verlauf: Enter und „In Liste zeigen“ für Rechnung und Fahrt

Fixture: Kontakt „Alpenblick GmbH“ mit vier Rechnungen, einem Angebot, einem Fahrzeug
`BZ 101` und zwei Fahrten (14.12. und 08.12.), wie in Runde 177. Die Maus wurde vor den
Tastendrücken auf die freie Fläche rechts neben dem Fenster gelegt, damit kein Hover-Rahmen
mittspielt. Die Reihenfolge im Fokusring ist: 20 = Fahrtzeile 14.12., 21 = „In Liste zeigen“
dieser Fahrt, 22 = Rechnungszeile `INV/2026/0004`, 23 = „In Liste zeigen“ dieser Rechnung.

| Datei | Inhalt |
|---|---|
| `r178-enter-invoice-focus-light.png` | Fokusring auf der Zeile `INV/2026/0004` nach 22 × Tab, hell |
| `r178-enter-invoice-light.png` | nach Enter auf der Rechnungszeile: Fenster „Rechnungen“ mit Detail `INV/2026/0004` (Kunde Alpenblick GmbH, Datum 08.12.2026) |
| `r178-enter-invoice-dark.png` | derselbe Weg im dunklen Design |
| `r178-enter-trip-light.png` | nach Enter auf der Fahrtzeile 14.12.: Fenster „Flotte“ mit „Fahrt erfassen“ (14.12.2026, BZ 101, 08:00–10:00, 120 km) |
| `r178-enter-trip-dark.png` | derselbe Weg im dunklen Design |
| `r178-list-invoice-light.png` | nach Enter auf „In Liste zeigen“ bei der Rechnung: Fenster „Rechnungen“, Reiter „Rechnungen“, Suchtext `INV/2026/0004`, Liste mit dem Treffer |
| `r178-list-invoice-dark.png` | derselbe Weg im dunklen Design |
| `r178-list-trip-light.png` | nach Enter auf „In Liste zeigen“ bei der Fahrt: Fenster „Flotte“, Reiter „Fahrtenbuch“, Suchtext `BZ 101`, beide Fahrten gefiltert |
| `r178-list-trip-dark.png` | derselbe Weg im dunklen Design |

**Dabei gefundener und behobener Fehler.** Vor der Korrektur öffnete Enter auf der fokussierten
Verlaufszeile nicht den Datensatz, sondern ein anderes Fenster (je nach Lauf Einstellungen,
Handbuch oder Produkte). Ursache: egui verarbeitet Tab schon vor dem eigenen Fokusring und
behielt parallel einen eigenen Fokus auf einem Hintergrund-Knopf; Enter löste dessen Klick aus.
`FocusState::begin_frame` verwirft jetzt diesen fremden egui-Fokus bei Tab sowie bei Enter/Space,
solange er nicht zum eigenen fokussierten Textfeld gehört (dort bleiben Leerzeichen und
Zeilenumbrüche erhalten). Für die native Hülle und den Browser gilt derselbe Code; die
Browser-Belege oben sind nach der Korrektur entstanden. Test:
`focus::tests::foreign_egui_focus_cannot_steal_enter_or_space`.

## 2. Frisches Konto: Setup-Vorlieben kommen als Konto-Vorlieben an

Ablauf im Browser mit gelöschter IndexedDB und gelöschtem `localStorage`: Einrichtung starten,
Deutsch wählen, Konto „Ada Tester“ / `ada` (Geschäftlich, Firma „Ada Test GmbH“, Passwort
`Testpass123!`, Sicherheitsantwort gesetzt), unter „Aussehen“ **Nordic Teal** und **Dunkel**
wählen, Apps-Schritt bestätigen, Konto erstellen, anmelden, danach neu laden.

| Datei | Inhalt |
|---|---|
| `r178-fresh-appearance.png` | Schritt „Aussehen“ mit gewähltem Akzent Nordic Teal und Darstellung Dunkel |
| `r178-fresh-apps.png` | Schritt „Apps“ der Einrichtung |
| `r178-fresh-login.png` | Anmeldeseite des frischen Kontos, Deutsch, dunkel, Akzent Teal |
| `r178-fresh-desktop.png` | Desktop nach der ersten Anmeldung: Deutsch, dunkel, Akzent Teal |
| `r178-fresh-settings-accent.png` | Einstellungen → „Personalisierung & Farben“: **Nordic Teal** mit Haken, **Dunkel** gewählt, Oberfläche Deutsch |
| `r178-fresh-reload.png` | Desktop nach dem Neuladen der Seite: weiterhin Deutsch, dunkel, Akzent Teal |

**Dabei gefundener und behobener Fehler.** Nach der Einrichtung stand im Konto „Windows Indigo“
statt „Nordic Teal“. Ursache: Die Host-Schleifen in `crates/web/src/lib.rs` und
`crates/ui/src/gallery.rs` haben die Wizard-Auswahlen schon während der Vorschau-Schritte
`take()`-entnommen und damit aus dem Einrichtungszustand entfernt; die Kontoanlage speicherte
deshalb keinen Akzent. Jetzt werden die Auswahlen während Einrichtung und Anmeldeseite nur
angezeigt und erst beim Öffnen der Sitzung entnommen und als Konto-Vorlieben gespeichert.
Test: `gallery::tests::setup_choices_survive_preview_frames_and_reach_account_preferences`.

## Was nur per Test belegt ist (nicht im Browser gesehen)

- Sichtprüfung der genannten Wege am **nativen** Desktop-Fenster (1440 × 900): offen; die
  Aufnahmen entstanden in der Vorschau bei 1024 × 659.
- Der Fokusring und die Tastaturwege für **Angebot** sowie für weitere Zeilen wurden in dieser
  Runde nicht erneut im Browser gesichtet; Runde 177 belegt Angebot per Klick.
