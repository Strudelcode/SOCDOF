# Runde 161 – Browser-Nachweise Feedback & Bugs (Playwright headless Chromium, http://127.0.0.1:8091/, 1440x900)

Alle Schritte mit echten Maus-Klicks und Tastatureingaben im headless Chromium.
Die Webhook-Adressen kamen nur aus Umgebungsvariablen beim lokalen Build (`trunk build`),
nie aus Dateien im Repository. Kein Bot-Token im lokalen Lauf.

## Ablauf

1. Einstellungen geöffnet, in der Werkzeugleiste „Feedback & Bugs“ geklickt → Feedback-Bildschirm.
2. Bug-Formular ausgefüllt und online gesendet → Forenbeitrag `1583833028998991924` (Beleg `r161-online-sent.png`).
3. Eintrag geöffnet, Antwort geschrieben und gesendet → Antwortnachricht `1583833048984723588`;
   „Aktualisieren“ geladen, Antwort bleibt sichtbar, keine Fehlermeldung (`r161-thread-messages.png`).
4. Offline: Feedback gesendet → Popup „Offline gespeichert. Dein Beitrag wird automatisch gesendet,
   sobald du wieder online bist.“, Eintrag mit Status `Wartet auf Versand` (`r161-offline-popup.png`).
5. Wieder online: Eintrag wird von selbst gesendet → Forenbeitrag `1583833097802088501` (`r161-auto-sent.png`).
6. Idee mit erzwungenem HTTP 500 → Status `Fehler`, Meldung „Senden fehlgeschlagen: HTTP 500“,
   Knopf „Erneut senden“ (`r161-failed-retry.png`); erneut senden → Forenbeitrag `1583833126499524609`
   (`r161-retry-sent.png`).
7. Seite neu geladen → 3 Einträge aus `localStorage` (`socdof-feedback-v1`) wieder da (`r161-after-reload.png`).
8. Dunkles Design geprüft (`r161-feedback-dark.png`).

## Aufräumen

Alle vier Testbeiträge wurden danach über die Webhook-Adresse gelöscht (HTTP 204 je Beitrag,
inklusive Foren-Startbeitrag samt Thread). Details in `r161-browser-proof.json`.

## Hinweise

- Discord bietet für Webhooks keinen Endpunkt zum Lesen von Nachrichten (`GET .../messages` → 404).
  Mit `SOCDOF_DISCORD_BOT_TOKEN` (CI: `DISCORD_BOT_TOKEN`) liest die App den Thread über
  `GET /channels/{thread_id}/messages?limit=50` mit Bot-Token; ohne Token bleibt der Thread leer
  bis auf eigene Antworten, die lokal gemerged werden. Der Bot-Token-Pfad ist nur per Unit-Test belegt.
- Popup-Text, Status, Fehlermeldungen und Formular sind in de/en/fr/es übersetzt; Fehlermeldungen
  nennen nur den HTTP-Status, nie die Webhook-Adresse.
- Seit Runde 163 liest der Web-Build nie einen Bot-Token; im Browser gelten die Webhooks als
  Rückfall, Tags und fremde Antworten liest nur die Desktop-App mit `SOCDOF_DISCORD_BOT_TOKEN`.
