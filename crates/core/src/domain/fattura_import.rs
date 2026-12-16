//! FatturaPA 1.2 XML import, port of `lib/fatturaPaParser.ts`.
//!
//! The reader is the counterpart of [`crate::domain::fattura::generate`]: it turns a received SdI
//! document back into the values the invoice form needs. Everything is read from the document
//! itself; the module opens no network connection and writes nothing.
//!
//! Amounts arrive as decimal text with a dot and up to eight fractional digits, so they are parsed
//! through [`Money::parse_scaled_decimal`] at the precision the document carries and then rounded
//! half away from zero to the target scale. Floats are never used for money.

use std::fmt;

use crate::docx::xml;
use crate::money::Money;

/// Supplier (cedente/prestatore) of the imported document.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportedVendor {
    /// Company name (`Anagrafica/Denominazione`).
    pub name: String,
    /// VAT number (`IdFiscaleIVA/IdCodice`).
    pub vat_number: String,
    /// Tax code (`CodiceFiscale`), often equal to the VAT number.
    pub fiscal_code: String,
    /// Street of the registered office.
    pub street: String,
    /// Postal code.
    pub zip: String,
    /// City.
    pub city: String,
    /// Two-letter country code.
    pub country: String,
}

/// One position (`DettaglioLinee`) of the imported document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedLine {
    /// Position number as written in the document.
    pub number: i64,
    /// Description.
    pub description: String,
    /// Quantity in thousandths (`1000` = one unit).
    pub quantity_milli: i64,
    /// Net unit price.
    pub unit_price: Money,
    /// Net line total when the document states it.
    pub line_total: Option<Money>,
    /// Tax rate in basis points (`1900` = 19 %).
    pub tax_rate_bp: i64,
    /// Line discount in basis points, from a `ScontoMaggiorazione` of type `SC`.
    pub discount_bp: i64,
}

/// One tax summary (`DatiRiepilogo`) of the imported document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedSummary {
    /// Tax rate in basis points.
    pub tax_rate_bp: i64,
    /// Taxable amount.
    pub taxable: Money,
    /// Tax amount.
    pub tax: Money,
}

/// Everything the invoice form takes from a received FatturaPA document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedFattura {
    /// `TD01`, `TD04`, `TD24`, empty when the document omits it.
    pub document_type: String,
    /// Currency code, `EUR` when the document omits it.
    pub currency: String,
    /// Document number.
    pub number: String,
    /// Issue date as written in the document (`YYYY-MM-DD`).
    pub issued_on: String,
    /// Due date as written in the document, when there is a payment schedule.
    pub due_on: Option<String>,
    /// Supplier.
    pub vendor: ImportedVendor,
    /// Customer name (`CessionarioCommittente/Anagrafica/Denominazione`).
    pub customer_name: String,
    /// Positions in document order.
    pub lines: Vec<ImportedLine>,
    /// Tax summaries in document order.
    pub summaries: Vec<ImportedSummary>,
    /// Total of the document when it states one.
    pub total_document: Option<Money>,
    /// Whether the two-euro stamp duty is marked (`BolloVirtuale` = `SI`).
    pub stamp_duty: bool,
}

/// Why a document could not be imported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportError {
    /// The text is not well-formed XML.
    Xml(String),
    /// The root element is not `FatturaElettronica`.
    NotAFattura(String),
    /// A required section is missing.
    Missing(&'static str),
    /// A numeric field does not hold a number.
    Amount(String),
}

impl fmt::Display for ImportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImportError::Xml(message) => write!(formatter, "XML nicht lesbar: {message}"),
            ImportError::NotAFattura(name) => {
                write!(formatter, "kein FatturaPA-Dokument: <{name}>")
            }
            ImportError::Missing(section) => write!(formatter, "Pflichtabschnitt fehlt: {section}"),
            ImportError::Amount(value) => write!(formatter, "kein Betrag: {value}"),
        }
    }
}

impl std::error::Error for ImportError {}

/// Parses a decimal with any number of fractional digits and rounds it to `places`.
fn scaled(text: &str, places: u32) -> Option<i64> {
    let compact = text.trim();
    if compact.is_empty() {
        return None;
    }
    let digits = compact
        .rfind(['.', ','])
        .map(|index| compact[index + 1..].len() as u32)
        .unwrap_or(0);
    if digits > 9 {
        return None;
    }
    let value = Money::parse_scaled_decimal(compact, digits)?;
    if digits <= places {
        let factor = 10_i64.checked_pow(places - digits)?;
        return value.checked_mul(factor);
    }
    let factor = 10_i64.checked_pow(digits - places)?;
    let half = factor / 2;
    let rounded = if value >= 0 {
        (value + half) / factor
    } else {
        -((-value + half) / factor)
    };
    Some(rounded)
}

fn money(
    element: Option<&xml::Element>,
    field: &'static str,
) -> Result<Option<Money>, ImportError> {
    let Some(element) = element else {
        return Ok(None);
    };
    let text = element.text();
    match scaled(&text, 2) {
        Some(cents) => Ok(Some(Money::from_cents(cents))),
        None => Err(ImportError::Amount(format!("{field}: {text}"))),
    }
}

fn rate_bp(element: Option<&xml::Element>) -> Result<i64, ImportError> {
    let Some(element) = element else {
        return Ok(0);
    };
    let text = element.text();
    scaled(&text, 2).ok_or(ImportError::Amount(format!("AliquotaIVA: {text}")))
}

fn text_of(element: Option<&xml::Element>) -> String {
    element
        .map(|element| element.text().trim().to_string())
        .unwrap_or_default()
}

/// Reads the first descendant that sits under one of the two document halves.
fn required<'a>(
    root: &'a xml::Element,
    section: &'static str,
) -> Result<&'a xml::Element, ImportError> {
    root.find(section).ok_or(ImportError::Missing(section))
}

/// Parses a FatturaPA 1.2 document into the values of the invoice form.
pub fn parse(input: &str) -> Result<ImportedFattura, ImportError> {
    let root = xml::parse(input).map_err(|error| ImportError::Xml(error.to_string()))?;
    if !root.is("FatturaElettronica") {
        return Err(ImportError::NotAFattura(root.name.clone()));
    }

    let header = required(&root, "FatturaElettronicaHeader")?;
    let body = required(&root, "FatturaElettronicaBody")?;
    let general = required(body, "DatiGenerali")?;
    let document = required(general, "DatiGeneraliDocumento")?;

    let number = text_of(document.child("Numero"));
    if number.is_empty() {
        return Err(ImportError::Missing("Numero"));
    }
    let issued_on = text_of(document.child("Data"));
    if issued_on.is_empty() {
        return Err(ImportError::Missing("Data"));
    }

    let vendor_block = required(header, "CedentePrestatore")?;
    let vendor_identity = required(vendor_block, "DatiAnagrafici")?;
    let vendor_seat = vendor_block.child("Sede");
    let vendor = ImportedVendor {
        name: text_of(
            vendor_identity
                .child("Anagrafica")
                .and_then(|element| element.child("Denominazione")),
        ),
        vat_number: text_of(
            vendor_identity
                .child("IdFiscaleIVA")
                .and_then(|element| element.child("IdCodice")),
        ),
        fiscal_code: text_of(vendor_identity.child("CodiceFiscale")),
        street: text_of(vendor_seat.and_then(|element| element.child("Indirizzo"))),
        zip: text_of(vendor_seat.and_then(|element| element.child("CAP"))),
        city: text_of(vendor_seat.and_then(|element| element.child("Comune"))),
        country: text_of(vendor_seat.and_then(|element| element.child("Nazione"))),
    };

    let customer_name = text_of(
        header
            .find("CessionarioCommittente")
            .and_then(|element| element.child("DatiAnagrafici"))
            .and_then(|element| element.child("Anagrafica"))
            .and_then(|element| element.child("Denominazione")),
    );

    let details = required(body, "DatiBeniServizi")?;
    let mut lines = Vec::new();
    for line in details.children_named("DettaglioLinee") {
        let number = scaled(&text_of(line.child("NumeroLinea")), 0).unwrap_or(0);
        let quantity_milli = scaled(&text_of(line.child("Quantita")), 3).unwrap_or(1000);
        let unit_price = money(line.child("PrezzoUnitario"), "PrezzoUnitario")?
            .ok_or(ImportError::Missing("PrezzoUnitario"))?;
        let mut discount_bp = 0;
        for adjustment in line.children_named("ScontoMaggiorazione") {
            if text_of(adjustment.child("Tipo")).eq_ignore_ascii_case("SC") {
                discount_bp += scaled(&text_of(adjustment.child("Percentuale")), 2).unwrap_or(0);
            }
        }
        lines.push(ImportedLine {
            number,
            description: text_of(line.child("Descrizione")),
            quantity_milli,
            unit_price,
            line_total: money(line.child("PrezzoTotale"), "PrezzoTotale")?,
            tax_rate_bp: rate_bp(line.child("AliquotaIVA"))?,
            discount_bp,
        });
    }
    if lines.is_empty() {
        return Err(ImportError::Missing("DettaglioLinee"));
    }

    let mut summaries = Vec::new();
    for summary in details.children_named("DatiRiepilogo") {
        summaries.push(ImportedSummary {
            tax_rate_bp: rate_bp(summary.child("AliquotaIVA"))?,
            taxable: money(summary.child("ImponibileImporto"), "ImponibileImporto")?
                .unwrap_or(Money::ZERO),
            tax: money(summary.child("Imposta"), "Imposta")?.unwrap_or(Money::ZERO),
        });
    }

    let due_on = general
        .find("DatiPagamento")
        .and_then(|element| element.child("DettaglioPagamento"))
        .and_then(|element| element.child("DataScadenzaPagamento"))
        .map(|element| element.text().trim().to_string())
        .filter(|value| !value.is_empty());

    let currency = {
        let value = text_of(document.child("Divisa"));
        if value.is_empty() {
            "EUR".to_string()
        } else {
            value
        }
    };

    Ok(ImportedFattura {
        document_type: text_of(document.child("TipoDocumento")),
        currency,
        number,
        issued_on,
        due_on,
        vendor,
        customer_name,
        lines,
        summaries,
        total_document: money(
            document.child("ImportoTotaleDocumento"),
            "ImportoTotaleDocumento",
        )?,
        stamp_duty: text_of(
            document
                .child("DatiBollo")
                .and_then(|element| element.child("BolloVirtuale")),
        )
        .eq_ignore_ascii_case("SI"),
    })
}

/// Formats the total of a document for a message, `—` when the document states none.
pub fn total_label(document: &ImportedFattura) -> String {
    match document.total_document {
        Some(total) => total.to_decimal_string(),
        None => "—".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::fattura::{generate, FatturaOptions};
    use crate::domain::invoice::{Invoice, InvoiceLine, InvoiceStatus};
    use crate::domain::settings::CompanyProfile;
    use uuid::Uuid;

    fn company() -> CompanyProfile {
        CompanyProfile {
            name: "Beispiel GmbH".to_string(),
            street: "Hauptstraße 1".to_string(),
            zip_city: "10115 Berlin".to_string(),
            country: "DE".to_string(),
            tax_id: "DE123456789".to_string(),
            currency: "EUR".to_string(),
            ..CompanyProfile::default()
        }
    }

    fn invoice() -> Invoice {
        Invoice {
            id: Uuid::nil(),
            number: "2026-0007".to_string(),
            contact_id: Uuid::nil(),
            status: InvoiceStatus::Sent,
            issued_at: 1_760_000_000_000,
            due_at: 1_762_592_000_000,
            currency_symbol: "€".to_string(),
            note: Some("Beratung & Service".to_string()),
            tax_total_override_cents: None,
            subject: None,
            sdi: Default::default(),
            channel: Default::default(),
            lines: vec![
                InvoiceLine {
                    description: "Beratung <Premium>".to_string(),
                    quantity_milli: 2_500,
                    unit_price: Money::from_cents(10_050),
                    tax_rate_bp: 1900,
                    discount_bp: 0,
                    product_id: None,
                },
                InvoiceLine {
                    description: "Material".to_string(),
                    quantity_milli: 1_000,
                    unit_price: Money::from_cents(4_999),
                    tax_rate_bp: 700,
                    discount_bp: 0,
                    product_id: None,
                },
            ],
        }
    }

    fn generated() -> String {
        generate(
            &invoice(),
            &company(),
            None,
            None,
            &FatturaOptions::default(),
        )
        .xml
    }

    #[test]
    fn reads_back_a_generated_document_without_loss() {
        let document = parse(&generated()).expect("generated document parses");
        assert_eq!(document.number, "2026-0007");
        assert_eq!(document.issued_on, "2025-10-09");
        assert_eq!(document.currency, "EUR");
        assert_eq!(document.document_type, "TD01");
        assert_eq!(document.vendor.name, "Beispiel GmbH");
        assert_eq!(document.vendor.vat_number, "DE123456789");
        assert_eq!(document.vendor.city, "Berlin");
        assert_eq!(document.vendor.country, "DE");
        assert_eq!(document.lines.len(), 2);
        assert_eq!(document.lines[0].description, "Beratung <Premium>");
        assert_eq!(document.lines[0].quantity_milli, 2_500);
        assert_eq!(document.lines[0].unit_price, Money::from_cents(10_050));
        assert_eq!(document.lines[0].tax_rate_bp, 1900);
        assert_eq!(document.lines[1].tax_rate_bp, 700);
        assert_eq!(document.summaries.len(), 2);
        // 2500 × 100,50 = 251,25 plus 49,99 = 301,24 net, 47,74 + 3,50 tax.
        assert_eq!(document.total_document, Some(Money::from_cents(35_248)));
        assert_eq!(document.total_document, Some(invoice().total_gross()));
        assert!(!document.stamp_duty);
    }

    #[test]
    fn keeps_a_headerless_document_out_and_names_the_missing_section() {
        assert_eq!(
            parse("<root/>"),
            Err(ImportError::NotAFattura("root".to_string()))
        );
        let error = parse("<p:FatturaElettronica xmlns:p=\"x\"/>").unwrap_err();
        assert_eq!(error, ImportError::Missing("FatturaElettronicaHeader"));
        assert!(error.to_string().contains("FatturaElettronicaHeader"));
    }

    #[test]
    fn rejects_malformed_xml_and_non_numeric_amounts() {
        assert!(matches!(
            parse("<p:FatturaElettronica>"),
            Err(ImportError::Xml(_))
        ));
        let broken = generated().replace(
            "<PrezzoUnitario>100.50</PrezzoUnitario>",
            "<PrezzoUnitario>abc</PrezzoUnitario>",
        );
        assert!(matches!(parse(&broken), Err(ImportError::Amount(_))));
    }

    #[test]
    fn rounds_amounts_with_more_than_two_decimals_half_away_from_zero() {
        assert_eq!(scaled("1.005", 2), Some(101));
        assert_eq!(scaled("-1.005", 2), Some(-101));
        assert_eq!(scaled("2.5", 3), Some(2_500));
        assert_eq!(scaled("", 2), None);
        assert_eq!(scaled("10,50", 2), Some(1_050));
    }

    #[test]
    fn reads_the_stamp_duty_and_the_credit_note_type() {
        let options = FatturaOptions {
            document_type: "TD04".to_string(),
            bollo: true,
            ..FatturaOptions::default()
        };
        let xml = generate(&invoice(), &company(), None, None, &options).xml;
        let document = parse(&xml).expect("credit note parses");
        assert_eq!(document.document_type, "TD04");
        assert!(document.stamp_duty);
    }
}
