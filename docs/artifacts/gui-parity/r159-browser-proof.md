# Runde 159 – Browser-Nachweise (Playwright headless Chromium, http://127.0.0.1:8091/, 1280x720)

Alle Nachweise mit echten Maus-Klicks (page.mouse) und echten Dateiauswahl-Events (filechooser) im headless Chromium.

## Kontakt-Detailkarte (Szene contacts/detail-demo)
- Scrollen: Mausrad über der Karte scrollt (r159-detail-scrolled.png).
- Klick „vCard (.vcf)“: Download `Muster_GmbH.vcf`, Blob 238 Bytes, Typ `text/vcard;charset=utf-8`.
- Klick „E-Mail-Entwurf (.eml)“: Download `EML_Entwurf_Muster_GmbH.eml`, Blob 644 Bytes, Typ `message/rfc822;charset=utf-8`.

## Kontaktliste (Szene contacts/demo)
- Klick „CSV exportieren“: Download `kontakte_export_2026-12-18.csv`, Blob 621 Bytes, Typ `text/csv;charset=utf-8`.
- Klick „vCard exportieren“: Download `kontakte_export_2026-12-18.vcf`, Blob 694 Bytes, Typ `text/vcard;charset=utf-8`.
- Klick „Import CSV / vCard“: Browser-Dateiauswahl öffnet sich (filechooser-Event). Gewählte `kontakte.csv` (2 Zeilen, Semikolon) wird gelesen, Vorschau-Dialog zeigt 2 Kontakte (r159-import-preview.png).
- Klick „Kontakte importieren“: Liste zeigt 6 Einträge, Gäste (2), neue Karten „Testfirma GmbH“ und „Zweite Firma AG“, Toast „Kontakte importiert“ (r159-import-done.png).
- Fehlerfall: Datei `nur_kopf.csv` (nur Kopfzeile, keine Daten) → saubere rote Meldung „Keine gültigen Kontakte zum Importieren oder Exportieren vorhanden.“ (r159-import-header-error.png). Kein `contacts_error_picker`.

## Flotte (Szene fleet/demo)
- Klick „Fahrtenbuch als CSV exportieren“: Download `Fahrtenbuch_Strudelcode GmbH_2026-12-18.csv`, Blob 871 Bytes, Toast „Fahrtenbuch exportiert.“ (r159-fleet-export.png).

## Buchhaltung (Szene accounting/demo)
- Klick „Export“: Download `buchhaltung_buchungen_2026-12-18.csv`, Blob 323 Bytes, Typ `text/csv;charset=utf-8` (r159-accounting-export.png).

## Restaurant (Szene restaurant/demo)
- Klick „Z-Bon/Tagesabschluss“: Dialog mit Tagesabschluss öffnet sich (r159-restaurant-zdialog.png).
- Klick „Z-Bon drucken (PDF)“: PDF-Dialog mit Vorschau und Dateiname `Z-Bon-2026-12-18.pdf` öffnet sich (r159-restaurant-pdf.png).
- Klick „PDF speichern“: Download `Z-Bon-2026-12-18.pdf`, Blob 1667 Bytes (r159-restaurant-pdf-saved.png).

## Behobene Fehler in diesem Pass
1. `crates/ui/src/file_pick.rs`: Das versteckte Dateifeld hatte `display: none`; Chromium verwarf dadurch die Dateiauswahl. Jetzt 1×1 px, transparent, off-screen (`position: fixed; left: -9999px; opacity: 0`). Außerdem wird das Feld nicht mehr direkt nach `click()` entfernt (das brach die Auswahl ab), sondern erst im `change`-Handler nach dem Lesen; alte Felder mit gleicher `data-picker`-ID werden vorher entfernt.
2. `crates/ui/src/file_pick.rs` + `contacts.rs`: Nach dem asynchronen `FileReader.onload` fehlte ein Repaint. `pick_text_file` bekommt jetzt `&egui::Context` und ruft in `onload`/`onerror` `request_repaint()` auf, damit der nächste Frame die Datei sicher übernimmt (sonst blieb z. B. die Fehlermeldung bei ungültiger Datei aus).
