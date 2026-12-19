# Runde 164 – Browser-Beleg Feedback & Bugs (Playwright headless Chromium, http://127.0.0.1:8091/, 1440x900)

Geöffnet wurde der Web-Build in einem frischen Browser-Kontext. Alle Schritte liefen mit echten
Maus-Klicks und Tastatureingaben. Die Webhook-Adressen im Build waren Dummy-Adressen; jede
Anfrage an `https://discord.com/**` hat Playwright beantwortet. Es gab keine echten Discord-Aufrufe
und keine Testbeiträge zum Löschen.

## Ablauf

1. Einrichtungs-Assistent mit echten Klicks durchlaufen: Sprache, Willkommen, Administratorkonto
   (inklusive Sicherheitsantwort), Design, Apps; danach auf dem Sperrbildschirm mit Passwort
   angemeldet.
2. Zwei Einträge in `localStorage` (`socdof-feedback-v1`) gelegt und die Seite neu geladen; die
   Anmeldung blieb erhalten. Danach „Feedback & Bugs“ geöffnet (`r162-feedback-list.png`):
   Formular, Hinweis „Kein Bot-Token aktiv …“, Liste „Meine Einsendungen“ mit Bug und Feedback,
   Status „Gesendet“.
3. Bug-Eintrag geöffnet, „Aktualisieren“ liest zwei Nachrichten über die gemockte Thread-API
   (`r162-feedback-detail-tags.png`): Tag-Chips „Prüfung ausstehend“ und „In Prüfung“, „Weitere
   Tags im Kanal: Bestätigt“, Antworten mit Kennzeichnung „Eigene Antwort“ und „Team / Discord“.
4. Zurück zur Liste, Offline-Zustand gesetzt (`navigator.onLine = false`), Feedback-Formular
   ausgefüllt und gesendet (`r162-feedback-offline-popup.png`): Popup „Offline gespeichert. Dein
   Beitrag wird automatisch gesendet, sobald du wieder online bist.“, neuer Eintrag oben mit
   Status „Wartet auf Versand“.

## Befund und Korrektur

- Im Listen-Screenshot war der Platzhalter „Modul / Bereich (optional)“ in der halben
  Formularbreite abgeschnitten („Zum Beispiel Rechnungen, Kontakte …“). Der Text
  `feedback_field_area_hint` ist jetzt in de/en/fr/es kürzer („z. B. Rechnungen, Kontakte“,
  „e.g. invoices, contacts“, „p. ex. factures, contacts“, „p. ej. facturas, contactos“).
  Danach Build und Aufnahmen wiederholt; der Platzhalter passt vollständig.
- Die Nachrichten-Autoren und die Kennzeichnung eigen/fremd waren im ersten Lauf nur wegen der
  ersten Mock-Antwort falsch (Autor als Text statt Discord-Objekt). Die Mock-Antwort nutzt jetzt
  die echte Discord-Form (`author.username`, `author.global_name`, `webhook_id`, `bot`); die App
  zeigt korrekt „SOCDOF App“ mit „Eigene Antwort“ und „StrudelTeam Helper“ mit „Team / Discord“.

## Hinweise

- Der Bot-Weg (Forenpost mit Tag, Tags und Antworten zurücklesen, löschen) ist hier nicht live
  gelaufen: Der Bot-Token liegt nur als GitHub-Secret `DISCORD_BOT_TOKEN` vor. Dafür gibt es den
  Workflow `.github/workflows/discord-selftest.yml` und den Befehl
  `socdof discord-selftest --kind <bug|feedback|idee>`.
- Der Web-Build enthält keinen Bot-Token. Die Detailansicht zeigt deshalb den Hinweis, dass Tags
  und fremde Antworten nur mit Bot-Token gelesen werden; im Test kamen die Daten aus der
  gemockten API.
