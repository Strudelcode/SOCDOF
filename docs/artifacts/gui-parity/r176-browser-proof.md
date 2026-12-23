# Runde 176 — Jahres-Verlaufsdiagramm in Berichten (hell/dunkel)

Aufgenommen mit `trunk build --release` (Web-Host) in Chromium 1440 × 900, Oberfläche Deutsch
(`socdof_language=de`), Fixture `/tmp/r176-data.sqlite` (Kopie von `/tmp/r173-data.sqlite`,
zusätzlich mit 20 Buchungen der Buchhaltung: 2026 in Januar, Februar, April, Juni, September,
November und Dezember, also Lücken in März, Mai, Juli, August und Oktober; 2025 in Oktober bis
Dezember; 2024 ohne Buchungen). Die Fixture liegt außerhalb des Repos. Das Berichtsmodul wurde
per Doppelklick auf die Kachel `Berichte` geöffnet, das Diagramm mit der Maus überfahren und das
Jahr über die Knöpfe ‹/› sowie das Auswahlfeld gewechselt.

## Belege

| Motiv | Hell | Dunkel |
|---|---|---|
| Diagramm mit Daten 2026: Kennzahlenzeile (Summe Einnahmen 30.150,00 €, Summe Ausgaben 8.590,00 €, Saldo 21.560,00 €, Bester Monat September), Legende, zwei Linien mit Flächen, Achsen mit Monatsnamen und Beträgen; Lücken in März, Mai, Juli, August und Oktober werden nicht verbunden; Callout und Zeile zu September 2026 (Einnahmen 6.400,00 €, Ausgaben 2.100,00 €, Saldo 4.300,00 €) | `r176-flow-data-light.png` | `r176-flow-data-dark.png` |
| Monatstabelle mit denselben zwölf Werten: Lücken als „–“, echte Werte je Monat, Summen/Saldo je Zeile | `r176-flow-table-light.png` | `r176-flow-table-dark.png` |
| Jahreswechsel auf 2025 über ‹: Kennzahlen 11.700,00 € Einnahmen, 2.850,00 € Ausgaben, 8.850,00 € Saldo, Bester Monat November; Linie und Fläche nur Oktober bis Dezember, Januar bis September als Lücke | `r176-year-2025-light.png` | `r176-year-2025-dark.png` |
| Auswahlfeld: geöffnete Jahresliste mit 2024, 2025, 2026 und 2027 (aktuelles Jahr ± zwei Jahre) | `r176-year-select-light.png` | `r176-year-select-dark.png` |
| Leerer Zustand 2024: Hinweis „Keine Daten im Jahr“ mit Erklärung statt leerem Diagramm; darunter die übrigen Berichte (Rechnungs-Kennzahlen, Status) unverändert | `r176-flow-empty-light.png` | `r176-flow-empty-dark.png` |

## Was geprüft wurde

- `cargo fmt --all -- --check`, Clippy `-D warnings` für Core, UI, CLI, App und Web (wasm),
  `cargo test -p socdof-ui --lib` (632 UI-Tests grün), `trunk build --release`.
- Core-Tests: `year_flow_builds_twelve_months_with_gaps_and_totals` (zwölf Monate, Lücke im
  Februar, echte Null im März, Summen, Saldo, bester Monat),
  `year_flow_keeps_years_apart_and_reports_empty_years` (Jahresgrenzen, leeres Jahr),
  `year_flow_picks_the_least_negative_month_when_every_month_loses` (bester Monat bei
  durchgehend negativem Saldo).
- UI-Tests: `flow_series_has_twelve_months_gaps_kpis_and_best_month` (Reihe, Lücken, echte Null,
  Kennzahlen, Tabelle, „–“), `switches_flow_years_and_reloads_the_series` (Jahreswechsel über
  `step_year`/`select_year`, leerer und belegter Jahrgang),
  `empty_flow_year_shows_a_hint_instead_of_a_chart` (Hinweis statt Diagramm/Kennzahlen).
  Keine Tests warten auf Zwischenbilder: `theme::headless_context` setzt Reduced Motion, die
  Linie ist dort sofort vollständig und die Zahlen stehen sofort auf dem Endwert. Die
  Linien-Reveal-Animation nutzt `motion::appear` (0,24 s), die Kennzahlen `kpi_cards`/
  `count_text`; mit `SOCDOF_REDUCE_MOTION=1` bzw. System-Reduced-Motion erscheint sofort der
  Endzustand.
- Datenquelle sind die Netto-Buchungen des Buchhaltungsjournals (`JournalKind::Income`/`Expense`),
  passend zur Buchhaltungs-Auswertung; die Monatsreihe wird im Core (`store::reports::load_year`)
  gebaut, die UI formatiert nur.
- Texte in de/en/fr/es: 19 neue Keys (`reports_col_balance/expense/income/month`,
  `reports_flow_balance/empty_hint/empty_title/expense/hint/income/subtitle/table_title/title`,
  `reports_kpi_balance/best_month/expense/income`, `reports_year_next/prev`), Katalog 3.971.
- Browser-Belege: Maus-Hover auf September 2026 zeigt Callout und Zeile, die Monatstabelle
  zeigt Lücken als „–“, der Wechsel auf 2025 und 2024 ändert Kennzahlen/Diagramm/Tabelle,
  das Auswahlfeld bietet 2024–2027 an; hell und dunkel mit klaren Kontrasten, Einnahmen
  durchgezogen mit Kreis, Ausgaben gestrichelt mit Raute (auch ohne Farbwahrnehmung
  unterscheidbar).

## Offen

- Sichtprüfung am echten Fenster (Hardware-Beschleunigung, echte Tastatur-/Mausbedienung,
  Reduced-Motion-Schalter): im Browser belegt, am nativen Fenster noch offen.
- Tastaturbedienung des Diagramms im Browser nicht per Screenshot belegt (Pfeiltasten nach
  Klick); die Monatstabelle deckt die Bedienung ohne Maus vollständig ab, und der UI-Test prüft
  die Reihe.
