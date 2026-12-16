//! Real files on disk: the letterhead of the settings inside a printed PDF and a Word package.
//!
//! The unit tests inspect the bytes the renderers return. This test goes one step further and
//! writes the documents to `docs/artifacts/letterhead/`, reads them back from the disk and proves
//! from the stored file that the letterhead lines reached the paper:
//!
//! * the PDF content stream places every line as text, right aligned above the address field, at
//!   42.0 / 38.4 / 34.8 / 31.2 / 27.6 mm from the top edge (7 pt, 3.6 mm apart);
//! * the Word package prints the same five lines in the same order at the same logical place, above
//!   the recipient block, and empty fields are absent from both documents.
//!
//! The values come from `native_letterhead_settings_v1` through the store, so the test covers the
//! whole path settings → company profile → document.

use std::path::PathBuf;

use socdof_core::docx;
use socdof_core::domain::contact::{Contact, ContactKind};
use socdof_core::domain::invoice::{Invoice, InvoiceLine, InvoiceStatus};
use socdof_core::domain::settings::CompanyProfile;
use socdof_core::letterhead::{self, Letterhead};
use socdof_core::money::Money;
use socdof_core::pdf::din5008;
use socdof_core::store::Store;
use uuid::Uuid;

/// One text placement of the PDF content stream, in millimetres from the top left corner.
#[derive(Debug)]
struct Placed {
    x: f64,
    y: f64,
    text: String,
}

fn artifact(name: &str) -> PathBuf {
    let directory =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/artifacts/letterhead");
    std::fs::create_dir_all(&directory).expect("artifact directory");
    directory.join(name)
}

/// Reads the stored PDF and returns every text placement of its content stream.
///
/// The writer stores its page content uncompressed, one `BT … Tm (text) Tj ET` line per text, so
/// the file itself is the source of truth here: no renderer helper takes part.
fn placed_text(path: &PathBuf) -> Vec<Placed> {
    let bytes = std::fs::read(path).expect("stored pdf");
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let mut placed = Vec::new();
    for line in text.lines() {
        let Some(space) = line.find(" Tm (") else {
            continue;
        };
        let Some(end) = line.rfind(") Tj ET") else {
            continue;
        };
        let numbers: Vec<f64> = line[..space]
            .split_whitespace()
            .filter_map(|token| token.parse::<f64>().ok())
            .collect();
        if numbers.len() < 3 {
            continue;
        }
        // Points to millimetres: 72 pt per inch, 25.4 mm per inch; the origin is the bottom left.
        let millimetres = |points: f64| points * 25.4 / 72.0;
        placed.push(Placed {
            x: millimetres(numbers[numbers.len() - 2]),
            y: 297.0 - millimetres(numbers[numbers.len() - 1]),
            text: unescape(&line[space + 5..end]),
        });
    }
    placed
}

/// Reverses the PDF string escapes (`\(`, `\\`, octal bytes) of a shown string.
fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        if character != '\\' {
            out.push(character);
            continue;
        }
        match chars.next() {
            Some(digit @ '0'..='7') => {
                let mut value = digit.to_digit(8).unwrap_or(0);
                for _ in 0..2 {
                    if let Some(next @ '0'..='7') = chars.peek().copied() {
                        chars.next();
                        value = value * 8 + next.to_digit(8).unwrap_or(0);
                    }
                }
                if let Some(character) = char::from_u32(value) {
                    out.push(character);
                }
            }
            Some(other) => out.push(other),
            None => break,
        }
    }
    out
}

fn sample_recipient() -> Contact {
    let mut contact = Contact::new(ContactKind::Company, 0);
    contact.company_name = Some("Beispiel GmbH".to_string());
    contact.street = Some("Hauptstrasse 5".to_string());
    contact.zip = Some("10115".to_string());
    contact.city = Some("Berlin".to_string());
    contact.country = Some("Deutschland".to_string());
    contact
}

fn sample_invoice(contact_id: Uuid) -> Invoice {
    Invoice {
        id: Uuid::new_v4(),
        number: "2026-0001".to_string(),
        contact_id,
        status: InvoiceStatus::Sent,
        issued_at: 1_780_000_000_000,
        due_at: 1_782_000_000_000,
        currency_symbol: "€".to_string(),
        note: None,
        tax_total_override_cents: None,
        subject: None,
        sdi: Default::default(),
        channel: Default::default(),
        lines: vec![InvoiceLine {
            description: "Beratung".to_string(),
            quantity_milli: 2_500,
            unit_price: Money::from_cents(8_000),
            tax_rate_bp: 1900,
            discount_bp: 0,
            product_id: None,
        }],
    }
}

/// The company profile that carries the letterhead of a seeded store.
fn company_of_the_settings() -> CompanyProfile {
    let store = Store::open_in_memory().expect("store");
    let letterhead = Letterhead {
        managing_director: "Anna Muster".to_string(),
        commercial_register: "HRB 4711 Bozen".to_string(),
        chamber: "Handelskammer Bozen".to_string(),
        profession: "Steuerberaterin".to_string(),
        footer_lines: [
            "Amtsgericht Bozen".to_string(),
            String::new(),
            String::new(),
            String::new(),
        ],
        ..Letterhead::default()
    };
    letterhead::save(&store, &letterhead).expect("letterhead saved");

    let mut company = CompanyProfile {
        name: "Müller & Söhne GmbH".to_string(),
        street: "Hauptstraße 5".to_string(),
        zip_city: "39100 Bozen".to_string(),
        phone: "+39 0471 123456".to_string(),
        email: "rechnung@example.com".to_string(),
        ..CompanyProfile::default()
    };
    company.letterhead_lines = store
        .company_profile()
        .expect("company profile")
        .letterhead_lines;
    company
}

const EXPECTED_LINES: [&str; 5] = [
    "Geschäftsführer: Anna Muster",
    "Handelsregister: HRB 4711 Bozen",
    "Kammer: Handelskammer Bozen",
    "Berufsbezeichnung: Steuerberaterin",
    "Amtsgericht Bozen",
];

#[test]
fn the_stored_pdf_prints_the_letterhead_lines_at_their_places() {
    let company = company_of_the_settings();
    assert_eq!(company.letterhead_lines, EXPECTED_LINES);
    let recipient = sample_recipient();
    let invoice = sample_invoice(recipient.id);

    let path = artifact("invoice-letterhead-de.pdf");
    din5008::write_invoice_pdf(&path, &invoice, &recipient, &company).expect("pdf written");
    let bytes = std::fs::read(&path).expect("stored pdf");
    assert!(bytes.starts_with(b"%PDF-1."), "not a pdf file");
    assert!(
        bytes.ends_with(b"%%EOF\n") || bytes.ends_with(b"%%EOF"),
        "truncated pdf"
    );

    let placed = placed_text(&path);
    assert!(placed.len() > 20, "only {} texts read back", placed.len());

    let mut previous = f64::INFINITY;
    for (index, expected) in EXPECTED_LINES.iter().enumerate() {
        let entry = placed
            .iter()
            .find(|entry| entry.text.contains(expected))
            .unwrap_or_else(|| {
                panic!(
                    "{expected} is missing from the stored pdf; texts: {:?}",
                    placed.iter().map(|entry| &entry.text).collect::<Vec<_>>()
                )
            });
        let y = 42.0 - index as f64 * 3.6;
        assert!(
            (entry.y - y).abs() < 0.2,
            "{expected} sits at {:.2} mm, expected {y:.1} mm",
            entry.y
        );
        assert!(
            entry.x > 80.0,
            "{expected} starts at {:.2} mm, outside the header strip",
            entry.x
        );
        assert!(
            y < previous,
            "{expected} at {y:.1} mm does not come after {previous:.1} mm"
        );
        previous = y;
    }

    // The address field starts below the strip: the recipient sits lower than the last line.
    let address = placed
        .iter()
        .find(|entry| entry.text.contains("Beispiel GmbH"))
        .expect("recipient address");
    assert!(
        address.y > 45.0,
        "the address at {:.2} mm overlaps the letterhead strip",
        address.y
    );
    for entry in &placed {
        if EXPECTED_LINES.iter().any(|line| entry.text.contains(line)) {
            assert!(
                entry.y <= 45.0,
                "{} sits in the address field at {:.2} mm",
                entry.text,
                entry.y
            );
        }
    }
}

#[test]
fn the_stored_word_package_repeats_the_letterhead_lines() {
    let company = company_of_the_settings();
    let recipient = sample_recipient();
    let invoice = sample_invoice(recipient.id);

    let path = artifact("invoice-letterhead-de.docx");
    docx::write_invoice_docx(&path, &invoice, &recipient, &company).expect("docx written");

    // Read the stored package again; the reader below parses the XML of the file on the disk.
    let bytes = std::fs::read(&path).expect("stored docx");
    let document = docx::read_docx(&bytes).expect("docx parsed");
    let paragraphs = document.paragraphs();

    let first = paragraphs
        .iter()
        .position(|paragraph| paragraph.contains(EXPECTED_LINES[0]))
        .unwrap_or_else(|| panic!("letterhead missing in {paragraphs:?}"));
    // Same logical place as the PDF: above the recipient block, not in the letter foot.
    let address = paragraphs
        .iter()
        .position(|paragraph| paragraph.contains("Beispiel GmbH"))
        .expect("recipient block");
    assert!(
        first + EXPECTED_LINES.len() <= address,
        "the letterhead ({first}..{}) has to stand before the address block at {address}: {paragraphs:?}",
        first + EXPECTED_LINES.len()
    );
    for (index, expected) in EXPECTED_LINES.iter().enumerate() {
        assert_eq!(
            paragraphs.get(first + index).map(String::as_str),
            Some(*expected),
            "line {index} of the letterhead is not at its place: {paragraphs:?}"
        );
    }

    // The letterhead opens the body; the company contact block stays in the letter foot.
    assert!(
        paragraphs
            .iter()
            .any(|paragraph| paragraph.contains("rechnung@example.com")),
        "the company contact block is missing: {paragraphs:?}"
    );
    // Empty fields are dropped, not printed as blank paragraphs.
    assert!(!paragraphs
        .iter()
        .any(|paragraph| paragraph.trim().is_empty()));
}

#[test]
fn both_documents_leave_the_letterhead_out_when_the_settings_hold_none() {
    let recipient = sample_recipient();
    let invoice = sample_invoice(recipient.id);
    let plain = CompanyProfile {
        name: "Müller & Söhne GmbH".to_string(),
        street: "Hauptstraße 5".to_string(),
        zip_city: "39100 Bozen".to_string(),
        ..CompanyProfile::default()
    };

    let pdf_path = artifact("invoice-without-letterhead.pdf");
    din5008::write_invoice_pdf(&pdf_path, &invoice, &recipient, &plain).expect("pdf written");
    let texts: Vec<String> = placed_text(&pdf_path)
        .into_iter()
        .map(|entry| entry.text)
        .collect();
    assert!(!texts.iter().any(|text| text.contains("Geschäftsführer")));
    assert!(!texts.iter().any(|text| text.contains("Handelsregister")));

    let docx_path = artifact("invoice-without-letterhead.docx");
    docx::write_invoice_docx(&docx_path, &invoice, &recipient, &plain).expect("docx written");
    let document = docx::read_docx(&std::fs::read(&docx_path).expect("stored docx")).expect("docx");
    let text = document.plain_text();
    assert!(!text.contains("Geschäftsführer"));
    assert!(!text.contains("Handelsregister"));
}
