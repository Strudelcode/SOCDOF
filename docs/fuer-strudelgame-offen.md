# Für Strudelgame offen — was nur du tun kannst

Stand: 31. Dezember 2026, Runde 194. Alles, was ohne dich machbar war, ist im Repository auf
`main` erledigt und lokal geprüft. Dieses Dokument listet die Handgriffe, die deinen Account, deinen
Rechner oder dein GitHub brauchen. Jeder Schritt ist für Einsteiger beschrieben.

Wichtig vorab: Dein GitHub-Actions-Kontingent ist bis **1. Januar 2027** aufgebraucht. Bis dahin
laufen keine Workflows. Die neuen Commits sind deshalb mit `[skip ci]` markiert, damit sie keine
Actions anstoßen. Der Workflow **„Discord bot selftest“** bleibt unangetastet und wartet auf dich.

---

## 1. Discord-Bot-Token als GitHub-Secret prüfen oder anlegen

Der Bot-Weg (Forenbeiträge mit Tag, Tags und Antworten zurücklesen, Beitrag wieder löschen) ist
bisher **nie live gelaufen**, weil auf dem Rechner kein Token lag. Damit der Selbsttest später
arbeiten kann, muss das Secret im GitHub-Repository liegen.

1. Öffne im Browser `https://github.com/Strudelcode/SOCDOF`.
2. Klicke oben auf **Settings** (Zahnrad, nur sichtbar, wenn du angemeldet bist und Admin bist).
3. Klicke in der linken Leiste auf **Secrets and variables**, dann auf **Actions**.
4. Sieh in der Liste **Repository secrets** nach, ob dort `DISCORD_BOT_TOKEN` steht.
   - **Wenn ja:** Fertig. Weiter mit Punkt 2.
   - **Wenn nein:** Klicke rechts oben auf **New repository secret**.
     - Feld **Name:** `DISCORD_BOT_TOKEN` (genau so, große Buchstaben).
     - Feld **Secret:** den Bot-Token des Discord-Bots einfügen (aus dem Discord Developer Portal,
       Reiter **Bot**, Knopf **Reset Token** bzw. **Copy**). Der Token wird nie angezeigt und nie
       in die Logs geschrieben.
     - Klicke **Add secret**. Danach steht `DISCORD_BOT_TOKEN` in der Liste.
5. Optional prüfen: Der Bot muss im Discord-Server die Rolle/Rechte haben, in den drei Forenkanälen
   Beiträge zu erstellen, zu lesen und zu löschen. Die Kanal- und Tag-IDs stehen fest im Code
   (Bug, Feedback, Idee); neue Discord-Tags werden später automatisch erkannt.

**Was danach passiert:** Der native Desktop-Build nutzt den Token nur auf deinem Rechner
(`SOCDOF_DISCORD_BOT_TOKEN`). Der Web-Build bekommt ihn nie, dort springen die Webhooks ein.

## 2. „Discord bot selftest“ in GitHub Actions starten (ab 1. Januar 2027)

Der Workflow ist auf **manuell** gestellt. Er legt einen echten Forenbeitrag mit Tag an, liest Tag
und Antworten zurück und löscht den Beitrag wieder. Es bleibt nichts im Discord stehen.

1. Öffne `https://github.com/Strudelcode/SOCDOF`.
2. Klicke oben auf den Reiter **Actions**.
3. Klicke in der linken Liste auf **Discord bot selftest**.
4. Klicke rechts auf **Run workflow**.
5. Im kleinen Fenster:
   - **Use workflow from:** `Branch: main` stehen lassen.
   - **Feedback type to create and delete again:** `bug` wählen (oder `feedback` / `idee`, jeweils
     ein eigener Lauf).
   - Klicke den grünen Knopf **Run workflow**.
6. Warte etwa 2–5 Minuten. Der neue Lauf erscheint oben in der Liste. Klicke darauf, dann auf
   **selftest (bug)**, dann auf **Run Discord bot selftest**, um das Log zu sehen.
7. **Wenn der Haken grün ist:** Der Bot-Weg ist live bestätigt. Im Discord ist kein Testbeitrag mehr
   vorhanden.
8. **Wenn der Lauf rot ist:** Öffne den roten Schritt **Run Discord bot selftest** und schicke mir
   die letzten Zeilen des Logs (keine Tokens, die stehen dort nicht drin). Häufigste Ursachen:
   Token abgelaufen oder Bot nicht im Server.

**Was danach passiert:** Das Secret wird nur zur Laufzeit an das CLI übergeben; der Test löscht
seinen Forenbeitrag selbst wieder.

## 3. Optional: Webhook-Geheimnisse für den Web-Build

Der Browser nutzt die drei Discord-Webhooks als Rückfall, weil dort kein Bot-Token erlaubt ist.
Die Adressen gehören in die Umgebung deiner Web-Auslieferung (z. B. GitHub Environment Variables
oder die Variablen deines Hosters), nicht in den Code.

1. Öffne wieder **Settings → Secrets and variables → Actions**.
2. Wechsle auf den Reiter **Variables** und prüfe, ob diese drei Einträge vorhanden sind:
   - `SOCDOF_DISCORD_WEBHOOK_BUG`
   - `SOCDOF_DISCORD_WEBHOOK_FEEDBACK`
   - `SOCDOF_DISCORD_WEBHOOK_IDEE`
3. Fehlt eine, klicke **New repository variable**, trage den Namen und die Webhook-Adresse des
   passenden Discord-Kanals ein und speichere.
4. Beim nächsten Web-Build prüfen: Einstellungen → **Feedback & Bugs** öffnen. Steht dort ein
   Hinweis, dass keine Webhook-Adresse aktiv ist, fehlt die Variable für diesen Bereich.

## 4. Natives Fenster auf deinem Rechner von Hand prüfen

Diese Punkte brauchen ein echtes Fenster mit Maus und Bildschirm. Der Browser-Test kann sie nicht
ersetzen.

1. Starte die Windows-App (installierte App oder das Fenster aus dem Release) und melde dich an.
2. **Fensterrahmen:** Ziehe das Fenster an der Titelleiste, ändere die Größe an der Ecke und drücke
   oben rechts auf das **X**. Erwartung: Die Rückfrage „Möchtest du die App wirklich schließen?“
   steht **vor** dem Fenster; „Abbrechen“ lässt die App offen, „Schließen“ beendet sie ganz.
3. **Minimieren und Maximieren** über die Knöpfe oben rechts: Die App verschwindet in die
   Taskleiste und kommt mit demselben Inhalt zurück. Der Inhalt wird nicht abgeschnitten.
4. **Taskleiste und Desktop:** Klicke mit der rechten Maustaste auf einen Taskleisten-Knopf und auf
   eine Desktop-Kachel. Erwartung: Das Menü öffnet sich über der Leiste und verdeckt nichts; ein
   Klick daneben oder **Escape** schließt es. Ziehe eine Kachel auf eine andere Stelle und starte
   die App neu — die Kachel steht wieder dort.
5. **Anzeige:** Stelle in den Einstellungen unter **Anzeige** die Skalierung auf 125 % und schalte
   das Nachtlicht ein, speichere und starte die App neu. Erwartung: Beides ist nach dem Anmelden
   sofort aktiv. Prüfe auch, ob die Taskleiste am unteren Rand vollständig sichtbar bleibt.
6. **Tastatur und Suche:** Drücke **Strg + K**. Erwartung: Die Suche öffnet sich, tippe z. B.
   „Rechnung“ und drücke **Escape**. Mit **F11** geht das Vollbild an und aus.
7. **Textwerk ↔ Editor:** Öffne den **Texteditor** (über die Kachel oder den Dashboard-Knopf),
   tippe einen Dokumentnamen und einen Satz, klicke oben rechts **Im Textwerk öffnen**. Erwartung:
   Das Textwerk öffnet sich mit dem Namen in der blauen Leiste und dem Satz auf der Seite.
   Wechsle auf den Reiter **Datei** und klicke **Im Editor speichern**. Erwartung: Oben erscheint
   kurz „Im Editor gespeichert“. Schließe das Fenster (oder lade die Seite neu) und öffne den
   **Texteditor** erneut: Der Text steht als Dokument in der linken Liste und bleibt nach einem
   Neustart erhalten.
8. **Rollen und Anmeldung:** Melde dich ab und wieder an. Erwartung: Beim Start erscheint die
   Anmeldekarte; nach dem Passwort sofort der Desktop.
9. **Rechnung und Kontakt → Editor:** Öffne **Rechnungen**, klicke bei einer Rechnung auf
   **Öffnen**, scrolle unten zur Aktionszeile und klicke **Im Editor öffnen**. Erwartung: Der
   **Texteditor** öffnet sich mit einem neuen Entwurf „Rechnung <Nummer>“, der Kontakt, Datum,
   Positionen, Summen und Notiz als Text enthält und oben „Ungespeicherte Änderungen“ zeigt.
   Schließe den Editor und wiederhole dasselbe aus **Kontakte** → Kontakt anklicken → unten
   **Im Editor öffnen**: Erwartung: Entwurf „Kontakt <Name>“ mit Anschrift, E-Mail und Telefon.
   Die Texte stammen aus den Stammdaten; der Entwurf ist ungespeichert und wird erst mit
   **Speichern** im Editor als Dokument abgelegt.

10. **Tastatur und Dunkelmodus an den Modulen:** Schalte auf Dunkel um und öffne nacheinander
    **Flotte**, **Restaurant**, **App Store**, **Rechnungen** und **Kontakte**. Drücke in jeder
    Ansicht mehrmals **Tab** und **Umschalt+Tab**: Der Fokusring bleibt sichtbar und wandert in
    Lesereihenfolge durch die Bedienelemente. Öffne in der Flotte **Fahrzeug hinzufügen** und im
    App Store eine Karte: Der Dialog liegt vollständig über dem Fenster; **Tab** bleibt im Dialog,
    **Enter** oder **Leertaste** löst den markierten Knopf aus, **Escape** schließt den Dialog und
    setzt den Fokus zurück auf den Auslöser. Prüfe im Dunkeln, dass gefüllte Knöpfe (rot „Löschen“,
    gelb „Neues Gericht“, grün „Verfügbar“) und aktive Reiter klar lesbar sind. Im Browser sind
    diese Wege mit `r168-*` belegt; offen bleibt die echte Tastatur am nativen Fenster.

11. **Lager und Kontakt an der Rechnung (nativer Druck/PDF):** Öffne **Rechnungen** →
    **Neue Rechnung**, wähle den Kontakt **Einkauf Nordlicht** und klicke **Aus Lager
    übernehmen**; übernimm **Handschuhe Nitril** zweimal, schließe den Picker und speichere als
    Entwurf. Öffne danach **Kontakte** → **Einkauf Nordlicht**, ändere die Firma und speichere,
    und öffne die Rechnung erneut: Erwartung: Die Rechnung zeigt weiterhin die alte Firma
    „Nordlicht Handels GmbH“. Drucke oder exportiere die Rechnung als PDF: Im Kopf muss der
    eingefrorene Empfänger stehen, nicht die geänderte Firma. Im Browser sind die Wege mit
    `r169-*` belegt; der native Druck/PDF-Weg ist am echten Fenster zu prüfen.

12. **Flotte an der Rechnung und Kilometersatz (nativer Druck/PDF):** Öffne **Einstellungen** →
    **Allgemein** und prüfe beim Feld **Kilometersatz**, dass 0,50 und darunter „0,50 € pro km“
    steht. Öffne dann **Rechnungen** → **Neue Rechnung**, scrolle zu den Positionen und klicke
    **Aus Fahrtenbuch übernehmen**. Erwartung: Der Picker listet deine Fahrten mit Datum, Strecke,
    Fahrzeug und Kontaktstatus; **Übernehmen** setzt eine Fahrt als Position mit Datum, Strecke,
    Fahrzeug und Betrag aus km × Satz ein. Prüfe bei einer Fahrt mit hinterlegtem Kontakt, dass
    der Empfänger automatisch gefüllt wird; bei einer Fahrt ohne Kontakt bleibt das Feld leer und
    ein Hinweis steht darunter. Speichere als Entwurf, ändere danach den Kilometersatz in den
    Einstellungen auf einen anderen Wert und öffne die Rechnung erneut: Erwartung: Die gespeicherte
    Position und ihr Betrag bleiben gleich. Drucke oder exportiere die Rechnung als PDF: Die
    Fahrtposition muss mit dem alten Satz erscheinen. Im Browser sind diese Wege mit `r170-*`
    belegt; der native Druck/PDF-Weg ist am echten Fenster zu prüfen.


13. **Angebot → Rechnung (Handprüfung):** Öffne **Rechnungen** und klicke oben auf **Angebote**.
    Lege mit **Neues Angebot** einen Entwurf an (Kontakt, Datum, Betreff, mindestens eine Position)
    und speichere ihn. Klicke in der Liste bei diesem Entwurf auf **In Rechnung umwandeln** und
    bestätige mit **Umwandeln**. Erwartung: Die neue Rechnung öffnet sich mit Positionen, Mengen,
    Preisen, Texten und dem Empfänger aus dem Angebot, trägt die nächste Nummer `INV/…` und zeigt
    oben „Angebot in Rechnung übernommen · INV/…“. Zurück in der Angebotsliste steht beim Angebot
    das Badge „In Rechnung übernommen“ mit Verweis auf die Rechnungsnummer, und der Knopf
    „In Rechnung umwandeln“ fehlt. Prüfe außerdem: Ein Angebot ohne Positionen zeigt im Dialog einen
    Hinweis und keinen Umwandeln-Knopf; ein leeres Angebot lässt sich nicht umwandeln. Ändere
    danach beim Kontakt Daten und öffne die Rechnung erneut: Der Empfänger bleibt der alte Stand
    (Snapshot). Escape schließt zuerst ein offenes Popup, dann den Dialog. Im Browser sind diese
    Wege mit `r171-*` belegt; die Sichtprüfung am nativen Fenster bleibt offen.

14. **Angebotsvorschau und -druck (Handprüfung am nativen Fenster):** Öffne **Rechnungen** und
    klicke oben auf **Angebote**. Klicke bei einem Angebot auf **Vorschau**. Erwartung: Der Dialog
    zeigt Firma, Titel „Angebot“, die Angebotsnummer `ANG/…`, das Angebotsdatum, „Gültig bis“,
    Status sowie den beim Speichern eingefrorenen Empfänger (ändere danach beim Kontakt Name oder
    Anschrift und öffne die Vorschau erneut: Der alte Stand bleibt). Scrolle in der Vorschau zu den
    Positionen, Summen und der Notiz. Klicke auf **PDF speichern** und prüfe die Datei im
    Zielordner: Nummer, Gültigkeit, Empfänger, Positionen und Summen müssen mit der Vorschau
    übereinstimmen. Bei leerem Dateinamen, fehlendem Empfänger oder Schreibfehler muss eine klare
    Meldung im Dialog stehen; Escape schließt die Vorschau. Prüfe außerdem den Ablauf aus Runde 172:
    Öffne bei einem Angebot ohne Positionen **In Rechnung umwandeln** und schließe den Dialog mit
    Escape, öffne **Bearbeiten** eines Entwurfs und brich ab, öffne dann **In Rechnung umwandeln**
    erneut und klicke auf **Umwandeln** — der Dialog muss den Klick annehmen und die Rechnung
    anlegen. Im Browser sind diese Wege mit `r172-*` belegt (inklusive Vorher/Nachher); der native
    PDF-Speicherweg und die Sichtprüfung am echten Fenster bleiben offen.

Zum Schluss prüfe die Bewegung aus Runde 173 am echten Fenster: Öffne in **Rechnungen → Angebote**
die **Vorschau** eines Angebots (Dialog blendet kurz ein, Escape schließt sofort), öffne **Berichte**
und achte darauf, dass Kennzahlen kurz hochzählen und der Statusbalken wächst. Stelle dann in
**Einstellungen → Darstellung** den Schalter **Bewegung reduzieren** ein (oder aktiviere die
Systemeinstellung bzw. `SOCDOF_REDUCE_MOTION=1`) und öffne Berichte und Dialog erneut: alles muss
sofort fertig erscheinen. Im Browser sind diese Wege mit `r173-*` belegt (Zwischenbilder mit
gestreckter Testuhr und Reduce-Motion-Vergleich); das Ausblenden der Dialogkarte beim Schließen ist
noch nicht animiert, und die Sichtprüfung am echten Fenster bleibt offen.

Wenn etwas nicht so aussieht oder sich nicht so anfühlt, mache ein Bildschirmfoto und beschreibe
den Schritt; ich kann es dann nachstellen.

Zum Schluss prüfe Runde 174 am echten Fenster: Öffne in **Rechnungen → Angebote** die **Vorschau**
eines Angebots und schließe sie mit dem Schließen-Knopf oder Escape — die Karte muss kurz
ausblenden und leicht nach unten gleiten, bevor die Liste wieder Eingaben annimmt; ein Klick auf
die verschwindende Karte darf nichts auslösen. Öffne und schließe einen Dialog schnell mehrfach
hintereinander, öffne einen Picker (Select, Menü oder Datum) und schließe ihn per Auswahl oder
Escape. In der Komponentengalerie zwei bis drei Meldungen auslösen: sie gleiten von links herein,
stapeln sich ohne Überdeckung, pausieren beim Darüberfahren, schließen per Klick und blenden nach
Ablauf mit Fade aus. Mit **Bewegung reduzieren** (Einstellungen, System oder
`SOCDOF_REDUCE_MOTION=1`) müssen alle Endzustände sofort erscheinen. Im Browser ist das Ausblenden mit `r174-dialog-*` belegt (Zwischenbild hell/dunkel,
Reduce-Motion-Vergleich), der Toast-Stapel mit `r174-toasts-*` aus dem Vorschau-Renderer der
Komponentengalerie; die Sichtprüfung am echten Fenster bleibt offen.

Zum Schluss prüfe Runde 175 am echten Fenster: Drücke auf dem Desktop, in einer geöffneten Modulansicht und im Web **Strg+K** (Windows/Linux) bzw. **Cmd+K** (macOS) — die Befehlspalette muss erscheinen; ebenso über den Suchknopf links neben den Fensterknöpfen in der Kopfleiste. Tippe `ANG/2026/0001` bzw. einen Kundennamen und prüfe, dass Treffer Typ-Chip und Zusatzinfo zeigen, die exakte Nummer oben steht, die Pfeiltasten die Auswahl bewegen und **Enter** direkt den Datensatz öffnet (Kontakt, Rechnung, Angebot, Artikel, Fahrt, Projekt), nicht nur das Modul. Eine Eingabe ohne Treffer muss den Hinweis mit Vorschlag zeigen, eine leere Eingabe Vorschläge; **Escape** schließt, der Fokus bleibt in der Palette. Mit **Bewegung reduzieren** müssen Palette und Schließen sofort erscheinen bzw. verschwinden. Im Browser sind diese Schritte mit `r175-palette-hits-*`, `r175-palette-keyboard-*`, `r175-palette-empty-*` und `r175-record-jump-*` hell und dunkel belegt; die Sichtprüfung am echten Fenster bleibt offen.

Zum Schluss prüfe Runde 176 am echten Fenster (Desktop und Web): Öffne **Berichte** und prüfe im Abschnitt „Einnahmen und Ausgaben“, dass für das aktuelle Jahr die Kennzahlenzeile (Summe Einnahmen, Summe Ausgaben, Saldo, bester Monat), die Legende und das Diagramm mit zwei Linien und Flächen erscheinen. Fahre mit der Maus über die Monatspunkte: Der Callout und die Zeile darunter müssen Monat, Einnahmen, Ausgaben und Saldo zeigen; Monate ohne Buchung müssen als Lücke sichtbar sein (keine Linie über die Lücke, Tabelle „–“), ein Monat mit nur einer Seite auf der anderen Seite `0,00 €`. Klicke ins Diagramm und wechsle mit den Pfeiltasten den Monat. Wechsle das Jahr über ‹/› und über das Auswahlfeld (aktuelles Jahr ± zwei Jahre): Kennzahlen, Linie und Tabelle müssen sich passend ändern, die Linie zeichnet sich neu auf; ein Jahr ohne Buchungen zeigt „Keine Daten im Jahr“ statt eines leeren Diagramms. Prüfe hell und dunkel, dass Einnahmen (durchgezogen, Kreis) und Ausgaben (gestrichelt, Raute) auch ohne Farbunterscheidung auseinanderzuhalten sind, und dass „Bewegung reduzieren“ sofort den Endzustand zeigt. Im Browser sind diese Schritte mit `r176-flow-data-*`, `r176-flow-table-*`, `r176-year-2025-*`, `r176-year-select-*` und `r176-flow-empty-*` hell und dunkel belegt; die Sichtprüfung am echten Fenster bleibt offen.


Zum Schluss prüfe Runde 177 am echten Fenster (Desktop und Web): Öffne **Kontakte**, wähle einen Kontakt mit Rechnungen, Angeboten und Fahrten und scrolle in der Detailansicht zum Bereich „Verlauf“. Die Zeilen müssen nach Datum absteigend stehen und je Zeile Typ, Nummer, Datum, Betrag und Status zeigen; Fahrten müssen über den Kontakt an der Fahrt oder am Fahrzeug erscheinen. Prüfe die vier Kennzahlen (Gesamtumsatz, offene Beträge, Anzahl Rechnungen, letzte Aktivität) und dass sie beim Öffnen hochzählen (mit „Bewegung reduzieren“ sofort auf dem Endwert). Klicke eine Zeile mit der Maus an und drücke bei einer anderen Zeile **Enter**: Beide müssen den Datensatz im richtigen Modul öffnen. Klicke bei einer Zeile auf **„In Liste zeigen“**: Die Liste des Moduls muss mit dem Suchtext der Nummer bzw. des Kennzeichens erscheinen. Öffne einen Kontakt ohne Einträge und prüfe den leeren Zustand mit `0,00 €`, `–` und „Noch keine Aktivität“, hell und dunkel. Im Browser sind Darstellung, leerer Zustand, Klick auf eine Rechnungszeile und „In Liste zeigen“ beim Angebot mit `r177-history-data-*`, `r177-history-rows-*`, `r177-history-empty-*`, `r177-history-open-light.png` und `r177-history-list-light.png` belegt (siehe `r177-browser-proof.md`); Enter und die Listenwege für Rechnung und Fahrt sind nur per Test belegt, die Sichtprüfung am echten Fenster bleibt offen.

## 5. Nach dem 1. Januar 2027: CI wieder laufen lassen

Bis dahin sind die Commits mit `[skip ci]` gepusht, damit GitHub keine Actions startet.

1. Öffne `https://github.com/Strudelcode/SOCDOF` → **Actions**.
2. Wähle links **Rust**.
3. Klicke rechts auf **Run workflow**, lasse `Branch: main` stehen und starte den Lauf.
4. Warte auf die drei Jobs **Format**, **Test** und **Desktop** (dauert je nach Warteschlange
   15–40 Minuten). Sind alle grün, ist der Stand zusätzlich in der Cloud bestätigt.
5. Optional: Prüfe unter **Actions**, ob der letzte Lauf von **Discord bot selftest** (Punkt 2)
   grün ist.

## 6. Nur bei Bedarf: Release- und Installer-Geheimnisse

Diese Secrets werden nur für einen echten Release oder signierten Windows-Installer gebraucht:

- `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, `TAURI_UPDATER_PUBKEY`
  (Selbst-Update/Signatur)
- `WINDOWS_CERTIFICATE`, `WINDOWS_CERTIFICATE_PASSWORD`, `WINDOWS_CERTIFICATE_THUMBPRINT`
  (signierter Windows-Installer)
- `DISCORD_THREAD_ID` (Release-Meldung in den Discord-Thread)

Prüfen kannst du sie genauso wie in Punkt 1 unter **Settings → Secrets and variables → Actions**.
Fehlt eines, schlägt nur der entsprechende Release-Schritt fehl; die App selbst läuft normal.

---

## Was ich noch nicht prüfen konnte

- **Discord-Bot live:** braucht `DISCORD_BOT_TOKEN` und einen Lauf von „Discord bot selftest“
  (Punkte 1 und 2). Webhook-Versand im Browser ist mit Attrappen belegt, nicht mit echten Kanälen.
- **Echtes natives Fenster:** Fensterrahmen, Ziehen, DPI, mehrere Bildschirme und echte
  Tastatureingabe (Punkt 4).
- **Echter Browserstart des Handbuchs** und ein frisches Konto nach dem Neuladen: im Preview-Panel
  gegengeprüft, auf einem echten Arbeitsplatz noch offen.

Zum Schluss prüfe Runde 178 am echten Fenster (Desktop und Web): Öffne **Kontakte**, wähle einen Kontakt mit Verlauf und scrolle zu den Zeilen. Setze den Fokus mit Tab auf eine Rechnungszeile und drücke **Enter**: Die Rechnung muss sich öffnen, nicht Einstellungen oder ein anderes Fenster. Wiederhole das mit einer Fahrtzeile (**Enter** öffnet „Fahrt erfassen“). Drücke bei einer Zeile **Tab** auf „In Liste zeigen“ und **Enter**: Rechnungen bzw. Fahrtenbuch müssen mit dem Suchtext der Nummer bzw. von `BZ 101` erscheinen. Prüfe das in hell und dunkel. Lege danach ein frisches Konto über die Einrichtung an (Sprache Deutsch, Darstellung Dunkel, Akzent Nordic Teal), melde dich an, öffne **Einstellungen → Personalisierung & Farben** und lade die Seite neu: Überall müssen Deutsch, Dunkel und Nordic Teal stehen bleiben (zusätzlich zu Schwarz- und Leerzeichen-Eingabe in Textfeldern). Im Browser sind diese Schritte mit `r178-enter-*`, `r178-list-*` und `r178-fresh-*` hell und dunkel belegt (siehe `r178-browser-proof.md`); die Sichtprüfung am echten Fenster bleibt offen.

Zum Schluss prüfe Runde 179 am echten Fenster und im Browser: Öffne das Startmenü über die Taskbar oder die Windows-Taste. Sieh dir die Karte **„SOCDOF Desktop herunterladen“** und die vier Schnellzugriffe **DE / Handbuch / GitHub / Feedback** an; die Beschriftungen müssen vollständig lesbar sein. Klicke nacheinander: **DE** öffnet das Sprachmodal (Escape schließt es), **Handbuch** öffnet das Fenster mit dem Titel „Handbuch“, **GitHub** öffnet das Repository im Browser, **Feedback** öffnet das Feedback-Fenster, die Karte öffnet die Release-Seite. Danach auf dem Desktop die Kachel **Lager** öffnen: Es muss „Lagerbewegungen“ erscheinen, kein „Zurück zu Produkte“. Klicke **Bewegung erfassen**, drücke **Escape** (nur der Dialog schließt, das Fenster bleibt) und noch einmal **Escape** (das Fenster schließt). Prüfe das hell und dunkel. Im Browser sind diese Schritte mit `r179-*` hell und dunkel und `r179-browser-proof.md` belegt (0 JS-Ausnahmen); die Sichtprüfung am echten Fenster und der echte Browserstart der externen Links bleiben offen.

Zum Schluss prüfe Runde 180 am echten Fenster und im Browser: Öffne das Lager-Modul mit einem Artikel (Bestand z. B. 3, Meldebestand 5). Die Karte „Bestände“ muss Artikel, SKU, Bestand, Mindestbestand und Status zeigen; tippe in die Suche `physisches lager` bzw. einen Artikelnamen und dann einen Unsinnstext: Bestände und Journal müssen je einen klaren leeren Zustand zeigen, der Ortsname muss die passende Buchung finden. Öffne „Bewegung erfassen“, wähle Menge 5, Herkunft Physisches Lager, Ziel Kunden, Beleg `WH/OUT/001` und speichere: Der Dialog muss offen bleiben und den roten Hinweis „Der Lagerbestand reicht für diesen Abgang nicht aus.“ samt „Bestand: 3 Stk“ zeigen; mit Menge 1 muss die Buchung klappen, der Bestand sinken und die Journalzeile erscheinen. Drücke im Startmenü Tab bis zur Download-Karte und zu den Chips DE/Handbuch/GitHub/Feedback: Der Fokusrahmen muss sichtbar sein, Enter bzw. Space müssen das Ziel öffnen, Escape muss schließen. Prüfe das hell und dunkel. Im Browser sind diese Schritte mit `r180-*` hell und dunkel und `r180-browser-proof.md` belegt (0 JS-Ausnahmen); die Sichtprüfung am echten Fenster bleibt offen.

Zum Schluss prüfe Runde 181 am echten Fenster und im Browser: Öffne mit einem frischen Konto ohne Artikel das Lager. Die Karte „Bestände (0)“ muss „Noch keine Artikel im Lager.“ zeigen und darunter „Lagerbewegungen“ den Leerzustand „Noch keine Lagerbewegungen“. Öffne dann das Startmenü und drücke Tab bis zu den drei Footer-Knöpfen: Power muss das Energie-Menü (Sperren/Abmelden/Beenden) öffnen, Theme muss zwischen hell und dunkel wechseln, Vollbild muss das Fenster in den Vollbildmodus schalten; Enter und Space müssen jeweils die fokussierte Aktion auslösen. Lege danach ein frisches Konto über die Einrichtung an und klicke im Kontoschritt auf „Bild hochladen“: Im Browser muss sich ein Dateiwähler für ein PNG öffnen, das Bild als runde Vorschau erscheinen und nach dem Anlegen sowie nach dem Neuladen auf dem Anmeldebildschirm und der Kontokachel sichtbar bleiben. Prüfe das hell und dunkel. Im Browser sind diese Schritte mit `r181-*` hell und dunkel und `r181-browser-proof.md` belegt (0 JS-Ausnahmen); die Sichtprüfung am echten Fenster und der native Dateidialog bleiben offen.

Zum Schluss prüfe Runde 182 am echten Fenster: Öffne **Projekte** und sieh dir die Kopfkarte an — Chip „Portfolio & Abrechnung“, „Neues Projekt“ und (im Kanban, sobald ein Projekt existiert) „Aufgabe hinzufügen“ müssen dort stehen; die doppelten Knöpfe in der Portfolio-/Kanban-Zeile sind weg. Prüfe den leeren Portfolio-Zustand mit Symbol, Titel, Hinweis und „+ Erstes Projekt anlegen“ sowie **Einkauf** ohne Bestellungen mit demselben Leerzustand. Speichere in Projekte, Flotte und im App Store (Aktivieren/Deaktivieren) und prüfe, dass die Rückmeldung als grünes Badge erscheint, ein Fehler als rotes. Gehe mit Tab auf „Neues Projekt“ und drücke Enter (Formular öffnet), dann Escape (Formular schließt). Im Browser sind diese Schritte hell und dunkel mit `r182-projects-*`, `r182-purchases-*` und `r182-appstore-badge-*` belegt (siehe `r182-browser-proof.md`); die Sichtprüfung am echten Fenster bleibt offen.

Zum Schluss prüfe Runde 183 am echten Fenster: Öffne mit einem frischen Konto das **Dashboard** und sieh dir die Karten „Letzte Rechnungen“ und „Letzte Lagerbuchungen“ an — beide müssen den gemeinsamen Leerzustand mit Symbol, Titel und Hinweis zeigen, die Lagerkarte zusätzlich „Erste Buchung anlegen“. Öffne den **Texteditor**, ändere ein Dokument und speichere: Die Rückmeldung erscheint als grünes Badge; ein Fehler (z. B. leerer Name) als rotes Badge. Prüfe beides hell und dunkel. Im Browser sind diese Schritte mit `r183-dashboard-empty-*` und `r183-editor-saved-*` belegt (siehe `r183-browser-proof.md`); die Sichtprüfung am echten Fenster bleibt offen.

Zum Schluss prüfe Runde 184 am echten Fenster und im Browser: Öffne **Therapie**, wechsle auf den Reiter **Steuerberater** und prüfe Jahres- und Monatswechsel, die vier Kennzahlen (Übertrag, Einnahmen, Ausgaben, Endbestand) sowie Kasse/Bank-Stand. Lege über **Neue Buchung** eine manuelle Ausgabe in der Kasse an (Datum, Beschreibung, Betrag) und prüfe, dass sie in der Tabelle des Monats erscheint und der Kassenstand sinkt. Öffne **Anfangssaldo**, trage Werte ein und prüfe, dass Übertrag und Endbestand sich ändern und nach einem Neuladen erhalten bleiben. Prüfe Suche und den Filter **Kasse/Bank**, den Leerzustand in einem Monat ohne Buchungen sowie **CSV (Monat)** und **Excel (Jahr)** als Downloads. Ein ungültiges Datum oder ein Betrag von 0 muss als roter Hinweis im offenen Dialog bleiben. Im Browser sind diese Schritte mit `r184-therapy-ledger-*` hell und dunkel belegt (siehe `r184-browser-proof.md`, 0 JS-Ausnahmen); die Sichtprüfung am echten Fenster bleibt offen. Nächster Schritt für das Kassenbuch: manuelle Buchungen auch im Kassenbuch bearbeiten und löschen (bisher nur in der Buchhaltung), Druckansicht und Bearbeiten des Ausstellernamens.

Zum Schluss prüfe Runde 185 am echten Fenster und im Browser: Öffne **Therapie → Steuerberater** mit mindestens einer manuellen Buchung. Unter der Tabelle erscheint **Manuelle Buchungen**; klicke **Bearbeiten**, ändere Betrag, Art oder Konto und speichere — Badge „Buchung aktualisiert“, Kennzahlen, Endbestand, Kasse/Bank und Tabellenzeile müssen sofort stimmen. Klicke **Löschen**, prüfe den Rückfrage-Dialog und bestätige — Badge „Buchung gelöscht“, die Zeile verschwindet, Kennzahlen und Journal stimmen. Öffne **Aussteller**, leere Eingabe muss abgelehnt werden, ein Name wie „Praxis Nord“ wird gespeichert und bleibt nach Neuladen erhalten. Klicke **Drucken**: Der Monat erscheint als saubere Seite ohne Tabs, Aktionen, Suche oder Filter; Escape führt zurück. Offen bleiben die Sichtprüfung am echten nativen Fenster und ein optionaler PDF-Export der Druckansicht.

Zum Schluss prüfe Runde 186 am echten Fenster und im Browser: Öffne **Therapie → Steuerberater** mit mindestens einer Buchung und einem Aussteller. Klicke **PDF (Monat)**: Im Browser muss die Datei `Kassenbuch_<Aussteller>_<Jahr>_<Monat>_<Monatsname>.pdf` heruntergeladen werden, die Seite zeigt den grünen Badge „PDF gespeichert“. Öffne die PDF: Titel, Aussteller, Zeitraum, Kennzahlen, Tabelle mit derselben Buchung und Fußzeile „Erstellt mit SOCDOF“ müssen sauber auf A4 stehen, ohne Knöpfe oder Filter; bei vielen Buchungen muss die Tabelle auf eine neue Seite mit wiederholter Kopfzeile umbrechen. Ein leerer Monat zeigt „Keine Buchungen in diesem Monat.“. Nativ muss sich der Speichern-Dialog öffnen. Offen bleibt die Sichtprüfung am echten nativen Fenster; die übrigen Modul-Lücken sind bewusste Abweichungen (kein Bondrucker/NFC, kein Drittanbieter-Sync, keine TSE-Hardware).

Zum Schluss prüfe Runde 187 am echten Fenster: Öffne nacheinander **Dashboard**, **App Store**, **Therapie**, **Kontakte** und **Termine** und achte darauf, dass alle Tab-Leisten gleich aussehen (aktiver Reiter gefüllt, gleiche Höhe, gleiche Rundung, gleicher Abstand). Öffne in **Therapie → Steuerberater** bei leerem Monat **Neue Buchung** und bei einer Suche ohne Treffer **Filter zurücksetzen**; beides muss direkt wirken, ohne dass ein zweiter Dialog aufgeht. Prüfe dieselben Leerzustände mit Aktion im **App Store** (Apps und Pakete), bei **Produkten**, **Kontakten**, **Terminen** und im **Dashboard** (der Knopf **Neuer Kontakt** springt in den Kontakte-Assistenten). Tippe mit Tab durch Tabs und Aktionsknöpfe: Der Fokusrahmen muss sichtbar sein. Halte die Maus über Flotten-Tabs und „Fahrten anzeigen“: Der Wechsel muss weich sein. Offen bleiben die Sichtprüfung am echten Fenster, die restlichen Spezial-Controls in Widgets, Restaurant und Textwerk sowie weitere Leerzustände ohne Aktion (z. B. Einkauf, Rechnungen, Berichte); sie stehen in `TODO.md`. Im Browser sind diese Schritte mit `r187-*` hell und dunkel belegt (siehe `r187-browser-proof.md`, 0 JS-Ausnahmen).

Runde 189 ist fertig: Die letzten Leerzustände ohne Aktion sind auf den gemeinsamen Baustein gehoben — **Lagerbewegungen**, **Flotte**, **Projekte**, **Benutzer**, **Studio**, **Support**, **Galerie** und **Einstellungen** nennen jetzt einen Satz und bieten eine sinnvolle Aktion (anlegen, hinzufügen, Filter zurücksetzen, Demo laden, Sicherung erstellen oder zur Benutzerverwaltung wechseln); kein toter Knopf. Die Browser-Lücken aus Runde 188 sind geschlossen: **Berichte**, **Angebote** und **Einkauf** sind hell belegt, Angebote auch dunkel, dazu Projekte und Einstellungen (Sicherung) hell und dunkel; 0 JS-Ausnahmen. `cargo test -p socdof-ui --test visual` ist grün, die Goldens blieben unverändert. Offen bleiben die native Sichtprüfung am echten Fenster und Einzelbelege im Browser für Lagerbewegungen, Flotte, Benutzer, Studio, Support und Galerie (durch Tests abgesichert); sie stehen in `TODO.md`. Belege: `r189-*` in `docs/artifacts/gui-parity/` und `r189-browser-proof.md`.

Runde 188 ist fertig: Spezial-Controls in **Textwerk**, **Widgets** und **Restaurant** teilen jetzt Fokus, Enter/Space und weiche Hover-Übergänge; im Browser mit Tab und Enter belegt. Leerzustände in **Einkauf**, **Rechnungen** (Liste und Angebote) und **Berichten** haben Aktionen (anlegen, Filter zurücksetzen, neu laden, aktuelles Jahr), ebenfalls hell und dunkel belegt. Die Golden-Snapshots des visuellen Tests sind neu erzeugt, weil die Szenen inzwischen die echten Screens mit gemeinsamer Optik zeichnen; `cargo test -p socdof-ui --test visual` ist grün und Teil der Prüfungen. Offen bleiben die native Sichtprüfung am echten Fenster und weitere Leerzustände ohne Aktion (Lagerbewegungen, Flotte, Projekte, Benutzer, Studio, Support, Galerie, Einstellungen); sie stehen in `TODO.md`. Belege: `r188-*` in `docs/artifacts/gui-parity/` und `r188-browser-proof.md`, 0 JS-Ausnahmen.

Runde 190 ist fertig: Die Testlücke ist geschlossen — `empty_stock_states_offer_an_action` läuft jetzt im Standardlauf mit (660 UI-Tests). Die fehlenden Browser-Einzelbelege hell (Lagerbewegungen, Flotte, Benutzer, Studio, Support) sind nachgeholt; die **Galerie** bleibt im Web-Build offen, weil „Zur Galerie“ dort nur einen leeren Desktop zeigt. Die neue Funktion sind **Serienrechnungen**: In Rechnungen öffnet der Knopf „Serienrechnungen“ die Liste; aus einer bestehenden Rechnung wird eine Serie mit Bezeichnung, Startdatum und Intervall (monatlich, vierteljährlich, jährlich) angelegt. „Fällige erzeugen“ erzeugt für jede fällige Periode einen Entwurf und schreibt die Serie fort; „Jetzt erzeugen“ erzeugt sofort eine Rechnung. Serien lassen sich pausieren, fortsetzen und löschen. Schema v34, 35 neue Sprachschlüssel, Katalog 4106, 0 JS-Ausnahmen. Offen: Galerie im Web-Build, kompletter Serien-Durchlauf im Browser mit Vorlage-Rechnung, native Sichtprüfung.

Runde 191 ist fertig: Der volle Serienrechnungs-Ablauf ist im Browser hell und dunkel mit echten Klicks belegt (Vorlage-Rechnung anlegen, Serie anlegen, Fällige erzeugen, pausieren, fortsetzen, löschen; erzeugte Rechnungen bleiben). Dabei fiel ein Fehler aus Runde 190 auf: Die Dialoge schlossen sich sofort selbst; das ist behoben. Die neue Funktion sind **Serienbestellungen** im Einkauf: Aus einer bestehenden Bestellung wird eine Serie mit Bezeichnung, Startdatum und Intervall angelegt; „Fällige erzeugen“ erzeugt Entwurfsbestellungen und schreibt die Serie fort, „Jetzt erzeugen“ sofort, Pausieren/Fortsetzen/Löschen inklusive. Schema v35, 30 neue Sprachschlüssel, Katalog 4136, 0 JS-Ausnahmen. Offen: native Sichtprüfung, voller Serienbestellungs-Ablauf hell.

Zum Schluss prüfe Runde 192 am echten Fenster: Öffne **Rechnungen → Angebote**, lege ein Vorlage-Angebot an und klicke **Serienangebote**. Prüfe Leerzustand, Dialog **Neue Serie** (Vorlage, Bezeichnung, Datum, Intervall), Anlegen, **Fällige erzeugen**, **Jetzt erzeugen**, **Pausieren**, **Fortsetzen** und **Löschen** mit Rückfrage samt Hinweis, dass erzeugte Angebote bleiben; prüfe danach die Angebotsliste. Prüfe außerdem **Rechnungen → Angebote** und **Einkauf → Serienbestellungen** hell und dunkel und die Leerzustände **Studio** (ohne Briefkopf) und **Benutzer** (Filter ohne Treffer). Im Browser sind diese Wege mit `r192-01..44` hell und dunkel belegt (siehe `r192-browser-proof.md`); die Sichtprüfung am echten Fenster bleibt offen.

Zum Schluss prüfe Runde 193 am echten Fenster: Öffne **Lager** und klicke **Inventur**. Prüfe den Dialog **Inventur zählen** mit einer Zeile je Artikel (Name, SKU, Buchbestand, Eingabefeld „Gezählt“, Live-Differenz). Gib Werte gleich dem Buchbestand ein und klicke **Inventur buchen** — es erscheint „Keine Abweichungen gefunden – nichts gebucht.“ Gib `x` ein — es erscheint „Bitte eine ganze Zahl ab 0 eingeben.“ Gib einen kleineren und einen größeren Wert ein und klicke **Inventur buchen** — es erscheint „Inventur gebucht.“, und im Journal stehen die neuen Buchungen mit dem Beleg **Inventur <Datum>** (Inventurverlust und Zugang vom Lieferanten). Öffne außerdem **App Store**, suche **Benutzer** und klicke **Öffnen**: Im Web-Build öffnet der Knopf jetzt die Benutzerverwaltung; im echten Fenster prüfe denselben Klick. Im Browser sind diese Wege mit `r193-01..19` hell und dunkel belegt (siehe `r193-browser-proof.md`).

Hinweis Runde 194: Der Knopf **Desktop-Ordner** im App Store (`AppStoreState::folder_request`) wirkt jetzt auch im Web-Build (Runde 194, vorher offen). Prüfe am echten Fenster: Öffne **App Store** → Reiter **App-Pakete**, klicke bei einem Paket **Desktop-Ordner**, schließe den App Store (Escape) und prüfe, dass die Ordnerkachel auf der nächsten freien Zelle liegt, nach einem Neustart noch da ist und sich mit einem Klick öffnet (Module des Pakets). Im Browser ist das mit `r194-01..08` hell und dunkel belegt (siehe `r194-browser-proof.md`).

Zum Schluss prüfe Runde 194 am echten Fenster: Öffne **Kalender** und klicke **Serientermine**. Lege zuerst einen Termin an („Neuer Termin“, z. B. „Wöchentliches Team-Meeting“), öffne dann **Serientermine**, klicke **Neue Serie** und prüfe Vorlagenauswahl, Bezeichnung, nächstes Datum und Rhythmus (wöchentlich, monatlich, vierteljährlich, jährlich); ein ungültiges Datum wie `32.11.2026` muss einen Fehler im Dialog melden. Speichere die Serie, prüfe die Karte (Rhythmus, Aktiv, nächstes Datum), klicke **Fällige erzeugen** (Termin wird angelegt, nächstes Datum und letzter Lauf werden fortgeschrieben), **Pausieren**/**Fortsetzen** und **Löschen** mit Rückfrage — die Liste ist danach leer, die erzeugten Termine bleiben im Kalender erhalten. Im Browser sind diese Wege mit `r194-09..18` hell und `r194-19..26` dunkel belegt (siehe `r194-browser-proof.md`).
