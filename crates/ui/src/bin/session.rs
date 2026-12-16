//! End-to-end session proof for the restaurant screen.
//!
//! The binary opens a **fresh** SQLite file, drives the real `restaurant` screen function with
//! synthetic pointer and keyboard events through a whole service day, and writes a PNG per state
//! plus a text dump of the store. It then starts itself again in `reopen` mode, which opens the
//! same file in a second process and proves that the paid receipt, the menu edits and the freed
//! table survived the restart.
//!
//! ```text
//! cargo run -p socdof-ui --bin socdof-ui-session
//! SOCDOF_SESSION_DIR=target/ui-session cargo run -p socdof-ui --bin socdof-ui-session
//! ```
//!
//! Every step prints `[ok] …` and the run exits non-zero on the first broken assertion.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use socdof_core::domain::restaurant::{self, MenuItem};
use socdof_core::domain::settings::Language;
use socdof_core::money::Money;
use socdof_core::store::Store;
use socdof_ui::focus::FocusState;
use socdof_ui::i18n::UiTexts;
use socdof_ui::offscreen::Offscreen;
use socdof_ui::restaurant::{restaurant, restaurant_control_id, RestaurantState, RestaurantView};
use socdof_ui::theme::{Appearance, Theme};
use uuid::Uuid;

/// Fixed clock, so the receipt numbers and the timestamps of two runs are comparable.
const NOW: i64 = 1_800_000_000_000;
const WIDTH: usize = 1280;
const HEIGHT: usize = 900;

fn main() {
    let mode = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "fresh".to_string());
    let out = std::env::var("SOCDOF_SESSION_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("target/ui-session"));
    let result = match mode.as_str() {
        "reopen" => reopen(&out),
        _ => fresh(&out),
    };
    match result {
        Ok(()) => println!("\nSESSION PASSED ({mode})"),
        Err(error) => {
            eprintln!("\nSESSION FAILED ({mode}): {error}");
            std::process::exit(1);
        }
    }
}

/// One headless application session: the real screen, a real store and a PNG writer.
struct Session {
    off: Offscreen,
    theme: Theme,
    texts: UiTexts,
    focus: FocusState,
    state: RestaurantState,
    store: Store,
    out: PathBuf,
}

impl Session {
    fn open(store: Store, language: Language, appearance: Appearance, out: PathBuf) -> Self {
        let mut session = Self {
            off: Offscreen::new(WIDTH, HEIGHT),
            theme: Theme::new(appearance, "indigo"),
            texts: UiTexts::embedded(language).expect("embedded catalogue"),
            focus: FocusState::default(),
            state: RestaurantState::new(),
            store,
            out,
        };
        // The desktop shell applies the palette to the context before it draws the module.
        session.theme.apply(session.off.ctx());
        session.state.reset_for_open(&session.store).expect("reset");
        session.settle();
        session
    }

    fn frame(&mut self, events: Vec<egui::Event>) {
        let Self {
            off,
            theme,
            texts,
            focus,
            state,
            store,
            ..
        } = self;
        off.run(events, |ctx| {
            restaurant(ctx, theme, texts, focus, state, store, NOW);
        });
    }

    fn settle(&mut self) {
        for _ in 0..4 {
            self.frame(Vec::new());
        }
    }

    fn rect(&self, name: &str) -> egui::Rect {
        self.off
            .ctx()
            .read_response(restaurant_control_id(name))
            .unwrap_or_else(|| panic!("control {name} was not drawn"))
            .rect
    }

    fn click(&mut self, name: &str) {
        let pos = self.rect(name).center();
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.frame(vec![egui::Event::PointerMoved(pos)]);
        self.settle();
        self.frame(vec![egui::Event::PointerMoved(pos), button(true)]);
        self.frame(vec![button(false)]);
        self.settle();
    }

    fn shot(&mut self, name: &str) -> PathBuf {
        let frame = self.off.capture(self.theme.palette.background);
        let path = self.out.join(name);
        frame.save(&path).expect("write png");
        println!(
            "[shot] {} ({} × {})",
            path.display(),
            frame.width,
            frame.height
        );
        path
    }

    fn set_draft(&mut self, edit: impl FnOnce(&mut MenuItem)) {
        let mut draft = self.state.dish_draft.clone().expect("open dish form");
        edit(&mut draft);
        self.state.dish_draft = Some(draft);
        self.settle();
    }

    fn texts_of_frame(&self) -> String {
        self.off.text()
    }
}

fn fresh(out: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if out.exists() {
        fs::remove_dir_all(out)?;
    }
    fs::create_dir_all(out)?;
    let database = out.join("session-store.sqlite");
    let store = Store::open(&database)?;
    println!("[ok] fresh store {}", database.display());
    // The migration ships the reference menu, but no demo orders and no demo guests.
    assert_eq!(
        store.restaurant_menu()?.len(),
        restaurant::default_menu().len(),
        "a fresh product store starts with exactly the shipped menu"
    );
    assert!(
        store.restaurant_orders()?.is_empty(),
        "a fresh product store starts without demo orders"
    );

    let mut app = Session::open(store, Language::De, Appearance::Light, out.to_path_buf());

    // ---- menu management ---------------------------------------------------
    println!("\n== Menu: create two dishes through the real dialog ==");
    let pizza = create_dish(
        &mut app,
        "Pizza Session",
        "pizza",
        1_200,
        700,
        "Tomaten, Mozzarella, Basilikum",
    );
    let drink = create_dish(
        &mut app,
        "Aperol Session",
        "drinks",
        900,
        1_900,
        "Prosecco, Aperol, Soda, Orange",
    );
    println!(
        "[ok] menu has {} dishes: {:?}",
        app.store.restaurant_menu()?.len(),
        app.store
            .restaurant_menu()?
            .iter()
            .map(|dish| dish.name.clone())
            .collect::<Vec<_>>()
    );

    println!("\n== Menu: edit a price and delete a dish ==");
    edit_dish_price(&mut app, pizza, 1_250);
    let removed = create_dish(
        &mut app,
        "Zwischengericht",
        "mains",
        500,
        700,
        "Nur zum Loeschen",
    );
    app.click("restaurant-tab-menu");
    assert_eq!(app.state.view, RestaurantView::Menu);
    let _ = app.shot("r115-session-menu.png");
    app.click(&format!("restaurant-delete-dish-{removed}"));
    assert!(app.state.confirm.is_some(), "delete asks before it runs");
    app.click("restaurant-confirm-yes");
    assert!(
        app.store.restaurant_menu_item(removed)?.is_none(),
        "the deleted dish is gone from the store"
    );
    assert_eq!(
        app.store
            .restaurant_menu_item(pizza)?
            .expect("dish")
            .price_cents,
        1_250
    );
    println!("[ok] price edit persisted, temporary dish deleted");

    // ---- seat a table and take an order with the quick-pick cards ----------
    println!("\n== Floor plan: seat a table and order from the quick pick ==");
    app.click("restaurant-tab-tables");
    app.click("restaurant-area-bar");
    app.click("restaurant-table-Bar Platz 1");
    assert_eq!(app.state.selected_table, "Bar Platz 1");
    assert!(
        app.state.active_order().is_none(),
        "a free table has no order before the first dish"
    );
    app.click(&format!("restaurant-dish-{pizza}"));
    app.click(&format!("restaurant-dish-{pizza}"));
    app.click(&format!("restaurant-dish-{drink}"));
    let order = app.state.active_order().expect("order opened").clone();
    assert_eq!(order.table_number, "Bar Platz 1");
    assert_eq!(order.item_quantity(), 3);
    let net_pizza = Money::from_cents(1_250).times(2).cents();
    let net_drink = Money::from_cents(900).cents();
    let expected_net = net_pizza + net_drink;
    let expected_tax = Money::from_cents(net_pizza).tax(700).cents()
        + Money::from_cents(net_drink).tax(1_900).cents();
    assert_eq!(order.subtotal_cents, expected_net, "net total");
    assert_eq!(order.tax_total_cents, expected_tax, "tax total");
    assert_eq!(
        order.total_cents,
        expected_net + expected_tax,
        "gross total"
    );
    println!(
        "[ok] order {} has 3 positions, net {} ct, tax {} ct, gross {} ct",
        order.id, order.subtotal_cents, order.tax_total_cents, order.total_cents
    );
    let _ = app.shot("r115-session-order.png");

    // ---- kitchen workflow --------------------------------------------------
    println!("\n== Kitchen: send, prepare, mark ready ==");
    app.click("restaurant-send-kitchen");
    let sent = app.store.restaurant_order(order.id)?.expect("order");
    assert_eq!(sent.status, "preparing");
    println!("[ok] 'An Kueche senden' stored status {}", sent.status);
    app.click("restaurant-tab-kitchen");
    assert_eq!(app.state.view, RestaurantView::Kitchen);
    let _ = app.shot("r115-session-kitchen.png");
    app.click(&format!("restaurant-kitchen-ready-{}", order.id));
    let ready = app.store.restaurant_order(order.id)?.expect("order");
    assert_eq!(ready.status, "ready");
    println!("[ok] 'Servierbereit' stored status {}", ready.status);
    let _ = app.shot("r115-session-kitchen-ready.png");

    // ---- billing and payment ----------------------------------------------
    println!("\n== Billing: card payment with tip ==");
    app.click("restaurant-tab-tables");
    app.click("restaurant-table-Bar Platz 1");
    app.click("restaurant-bill");
    assert!(app.state.bill_open, "the bill dialog opens for the table");
    app.click("restaurant-pay-card");
    assert_eq!(app.state.payment_method, "card");
    app.state.tip_cents = 200;
    app.settle();
    let _ = app.shot("r115-session-bill.png");
    app.click("restaurant-bill-finalize");
    assert!(!app.state.bill_open, "the dialog closes after checkout");

    let paid = app.store.restaurant_order(order.id)?.expect("order");
    assert_eq!(paid.status, "paid");
    assert_eq!(paid.payment_method.as_deref(), Some("card"));
    assert_eq!(paid.tip_cents, 200);
    assert_eq!(paid.total_cents, expected_net + expected_tax);
    assert_eq!(paid.cash_tendered_cents, None);
    let receipt_number = paid.receipt_number.clone().expect("receipt number");
    assert_eq!(paid.paid_at, Some(NOW));
    assert!(
        app.store.restaurant_open_order("Bar Platz 1")?.is_none(),
        "the table is free after payment"
    );
    println!(
        "[ok] paid {} with {} for {} ct + 200 ct tip, receipt {}, table free",
        paid.table_number,
        paid.payment_method.as_deref().unwrap_or("?"),
        paid.total_cents,
        receipt_number
    );

    let invoices = app.store.list_invoices()?;
    let invoice = invoices
        .iter()
        .find(|invoice| invoice.number == receipt_number)
        .expect("invoice for the receipt");
    let invoice_gross: i64 = invoice.lines.iter().map(|line| line.gross().cents()).sum();
    assert_eq!(invoice_gross, expected_net + expected_tax);
    assert_eq!(invoice.tax_total_override_cents, Some(expected_tax));
    let receipts = app.store.pos_orders_between(0, NOW + 86_400_000)?;
    let receipt = receipts
        .iter()
        .find(|receipt| receipt.receipt_number == receipt_number)
        .expect("POS receipt for the table");
    assert_eq!(receipt.total_gross().cents(), expected_net + expected_tax);
    println!(
        "[ok] invoice {} and POS receipt {} stored with {} ct",
        invoice.number,
        receipt.receipt_number,
        receipt.total_gross().cents()
    );

    // ---- history and receipt dialog ---------------------------------------
    println!("\n== History: the paid receipt is listed and readable ==");
    app.click("restaurant-tab-history");
    let currency = app.store.company_profile()?.currency;
    let history_amount =
        Money::from_cents(paid.total_cents + paid.tip_cents).format_localized(&currency);
    let rendered = app.texts_of_frame();
    assert!(
        rendered.contains("Bar Platz 1"),
        "history lists the paid table"
    );
    assert!(
        rendered.contains(&history_amount),
        "history shows the paid amount {history_amount}"
    );
    assert!(
        rendered.contains(&app.texts.get("restaurant_paid").to_string()),
        "history marks the row as paid"
    );
    println!("[ok] history lists Bar Platz 1 with {history_amount}");
    let _ = app.shot("r115-session-history.png");
    app.click(&format!("restaurant-receipt-{}", order.id));
    assert!(app.state.receipt.is_some());
    app.settle();
    assert!(app.texts_of_frame().contains(&receipt_number));
    let _ = app.shot("r115-session-receipt.png");
    app.click("restaurant-receipt-close");
    assert!(app.state.receipt.is_none());
    println!("[ok] receipt dialog shows {receipt_number} and closes again");

    // ---- language switching ----------------------------------------------
    println!("\n== Languages: de / en / fr / es render their own labels ==");
    app.click("restaurant-tab-menu");
    let german_tab = app.texts.get("restaurant_tab_menu").to_string();
    for (name, language) in [
        ("de", Language::De),
        ("en", Language::En),
        ("fr", Language::Fr),
        ("es", Language::Es),
    ] {
        app.texts = UiTexts::embedded(language)?;
        app.settle();
        let expected = app.texts.get("restaurant_tab_menu").to_string();
        let expected_title = app.texts.get("restaurant_menu_title").to_string();
        let rendered = app.texts_of_frame();
        assert!(
            rendered.contains(&expected),
            "the {name} screen renders its tab label {expected}"
        );
        assert!(
            rendered.contains(&expected_title),
            "the {name} screen renders its menu title {expected_title}"
        );
        if language != Language::De {
            assert!(
                german_tab != expected,
                "the {name} screen is not the German screen"
            );
        }
        println!("[ok] {name}: tab '{expected}', title '{expected_title}'");
        let _ = app.shot(&format!("r115-session-lang-{name}.png"));
    }

    // ---- theme switching --------------------------------------------------
    println!("\n== Themes: light and dark paint different backgrounds ==");
    app.texts = UiTexts::embedded(Language::De)?;
    let mut backgrounds = Vec::new();
    for (name, appearance) in [("light", Appearance::Light), ("dark", Appearance::Dark)] {
        app.theme = Theme::new(appearance, "indigo");
        app.theme.apply(app.off.ctx());
        app.settle();
        let frame = app.off.capture(app.theme.palette.background);
        let palette = app.theme.palette.background;
        assert_eq!(
            frame.pixel(2, 2),
            [palette.r(), palette.g(), palette.b(), 255],
            "the {name} frame is filled with the {name} palette background"
        );
        assert!(frame.pixel(2, 2) != [0, 0, 0, 0]);
        backgrounds.push(frame.pixel(2, 2));
        let path = app.shot(&format!("r115-session-theme-{name}.png"));
        println!(
            "[ok] {name} background #{:02x}{:02x}{:02x} -> {}",
            palette.r(),
            palette.g(),
            palette.b(),
            path.display()
        );
        assert!(frame.width == WIDTH && frame.height == HEIGHT);
    }
    assert_ne!(
        backgrounds[0], backgrounds[1],
        "light and dark do not share a background"
    );

    // ---- state dump and a real second process -----------------------------
    println!("\n== Persistence: dump, close, reopen in a second process ==");
    let before = dump(&app.store)?;
    let dump_path = out.join("state-before-restart.txt");
    fs::write(&dump_path, &before)?;
    println!("[ok] state dump {}", dump_path.display());
    println!("{before}");
    drop(app);

    let status = std::process::Command::new(std::env::current_exe()?)
        .arg("reopen")
        .env("SOCDOF_SESSION_DIR", out)
        .status()?;
    assert!(status.success(), "the reopened session failed");
    Ok(())
}

fn reopen(out: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let database = out.join("session-store.sqlite");
    let store = Store::open(&database)?;
    println!("[ok] reopened {}", database.display());
    let after = dump(&store)?;
    let before = fs::read_to_string(out.join("state-before-restart.txt"))?;
    assert_eq!(
        before.trim_end(),
        after.trim_end(),
        "the store changed across the restart"
    );

    let orders = store.restaurant_orders()?;
    let paid = orders
        .iter()
        .find(|order| order.status == "paid")
        .expect("the paid order survived the restart");
    let receipt_number = paid.receipt_number.clone().expect("receipt number");
    assert_eq!(paid.payment_method.as_deref(), Some("card"));
    assert_eq!(paid.tip_cents, 200);
    assert!(
        store.restaurant_open_order("Bar Platz 1")?.is_none(),
        "the paid table is still free after the restart"
    );
    let menu = store.restaurant_menu()?;
    assert_eq!(
        menu.len(),
        restaurant::default_menu().len() + 2,
        "menu edits survived"
    );
    let created = menu
        .iter()
        .find(|dish| dish.name == "Pizza Session")
        .expect("the created dish survived");
    assert_eq!(created.price_cents, 1_250, "the edited price survived");
    assert!(
        !menu.iter().any(|dish| dish.name == "Zwischengericht"),
        "the deleted dish is still gone"
    );
    println!(
        "[ok] after restart: receipt {} ({} ct), table Bar Platz 1 free, {} dishes, edited price {} ct",
        receipt_number,
        paid.total_cents,
        menu.len(),
        created.price_cents
    );

    let mut app = Session::open(store, Language::De, Appearance::Light, out.to_path_buf());
    app.click("restaurant-tab-history");
    assert!(
        app.texts_of_frame().contains("Bar Platz 1"),
        "the reopened app lists the paid table in the history"
    );
    app.click(&format!("restaurant-receipt-{}", paid.id));
    app.settle();
    assert!(
        app.texts_of_frame().contains(&receipt_number),
        "the reopened app reads the receipt number back from the store"
    );
    let _ = app.shot("r115-session-restart.png");
    println!("[ok] the reopened app lists {receipt_number} in its receipt dialog");
    Ok(())
}

fn create_dish(
    app: &mut Session,
    name: &str,
    category: &str,
    net: i64,
    tax_bp: i64,
    ingredients: &str,
) -> Uuid {
    app.click("restaurant-new-dish");
    assert!(app.state.dish_draft.is_some());
    app.set_draft(|dish| {
        dish.name = name.to_string();
        dish.category = category.to_string();
        dish.price_cents = net;
        dish.tax_rate_bp = tax_bp;
        dish.ingredients = ingredients.to_string();
        dish.emoji = if category == "drinks" {
            "🥤".to_string()
        } else {
            "🍕".to_string()
        };
    });
    app.click("restaurant-dish-save");
    assert!(app.state.dish_draft.is_none(), "the dialog closed");
    let dish = app
        .store
        .restaurant_menu()
        .expect("menu")
        .into_iter()
        .find(|dish| dish.name == name)
        .unwrap_or_else(|| panic!("{name} was not stored"));
    assert_eq!(dish.price_cents, net);
    assert_eq!(dish.tax_rate_bp, tax_bp);
    println!(
        "[ok] created '{}' ({} ct, {} bp, {}) as {}",
        dish.name, dish.price_cents, dish.tax_rate_bp, dish.category, dish.id
    );
    dish.id
}

fn edit_dish_price(app: &mut Session, id: Uuid, net: i64) {
    app.click("restaurant-tab-menu");
    app.click(&format!("restaurant-edit-dish-{id}"));
    assert!(app.state.dish_draft.is_some(), "the editor opened");
    app.set_draft(|dish| dish.price_cents = net);
    app.click("restaurant-dish-save");
    let stored = app
        .store
        .restaurant_menu_item(id)
        .expect("read dish")
        .expect("edited dish");
    assert_eq!(stored.price_cents, net, "the edited price is stored");
    println!("[ok] edited '{}' to {} ct", stored.name, stored.price_cents);
}

/// Deterministic text view of everything the session wrote, so two runs can be compared.
fn dump(store: &Store) -> Result<String, Box<dyn std::error::Error>> {
    let mut out = String::new();
    let mut menu = store.restaurant_menu()?;
    menu.sort_by(|a, b| a.name.cmp(&b.name));
    writeln!(out, "MENU {}", menu.len())?;
    for dish in &menu {
        writeln!(
            out,
            "  {} | {} | {} | net {} | tax {} | available {}",
            dish.id,
            dish.name,
            dish.category,
            dish.price_cents,
            dish.tax_rate_bp,
            dish.is_available
        )?;
    }
    let mut orders = store.restaurant_orders()?;
    orders.sort_by_key(|order| order.id);
    writeln!(out, "ORDERS {}", orders.len())?;
    for order in &orders {
        writeln!(
            out,
            "  {} | {} | {} | items {} | net {} | tax {} | gross {} | tip {} | payment {:?} | receipt {:?} | paid_at {:?}",
            order.id,
            order.table_number,
            order.status,
            order.item_quantity(),
            order.subtotal_cents,
            order.tax_total_cents,
            order.total_cents,
            order.tip_cents,
            order.payment_method,
            order.receipt_number,
            order.paid_at
        )?;
        let mut items = order.items.clone();
        items.sort_by(|a, b| a.name.cmp(&b.name));
        for item in items {
            writeln!(
                out,
                "     {} x {} ({} ct net, {} bp) notes {:?}",
                item.qty, item.name, item.price_cents, item.tax_rate_bp, item.notes
            )?;
        }
        writeln!(
            out,
            "     open_for_table: {:?}",
            store
                .restaurant_open_order(&order.table_number)?
                .map(|open| open.id)
        )?;
    }
    let mut invoices = store.list_invoices()?;
    invoices.sort_by(|a, b| a.number.cmp(&b.number));
    writeln!(out, "INVOICES {}", invoices.len())?;
    for invoice in &invoices {
        let gross: i64 = invoice.lines.iter().map(|line| line.gross().cents()).sum();
        writeln!(
            out,
            "  {} | {:?} | lines {} | gross {} | tax_override {:?} | contact {}",
            invoice.number,
            invoice.status,
            invoice.lines.len(),
            gross,
            invoice.tax_total_override_cents,
            invoice.contact_id
        )?;
    }
    let mut receipts = store.pos_orders_between(0, NOW + 86_400_000)?;
    receipts.sort_by(|a, b| a.receipt_number.cmp(&b.receipt_number));
    writeln!(out, "POS_RECEIPTS {}", receipts.len())?;
    for receipt in &receipts {
        writeln!(
            out,
            "  {} | {:?} | gross {} | cash_given {:?}",
            receipt.receipt_number,
            receipt.payment_method,
            receipt.total_gross().cents(),
            receipt.cash_given.map(|money| money.cents())
        )?;
    }
    Ok(out)
}
