//! Inspection hook for the automated GUI parity runs.
//!
//! The desktop is painted into a canvas, so a browser script cannot read the screen the way it reads
//! the reference's DOM. This module keeps a small, machine readable description of what the desktop
//! drew in the last frame: the rectangles of the desktop tiles, the taskbar pins, the search pill and
//! the tray chips, together with a state blob the host fills in. `scripts/gui-parity/desktop-functions.mjs`
//! clicks those rectangles and checks the target that opens, which is how the two editions are
//! compared control by control.
//!
//! Nothing here changes what is painted; the recording is a side effect of the normal frame.

use std::cell::RefCell;

use egui::Rect;

/// One interactive region of the last frame.
struct Region {
    /// Which control the rectangle belongs to (`tile`, `pin`, `search`, `locale`).
    kind: &'static str,
    /// Slug or label of the control.
    id: String,
    /// Rectangle in points, `[x, y, width, height]`.
    rect: [f32; 4],
}

thread_local! {
    static REGIONS: RefCell<Vec<Region>> = const { RefCell::new(Vec::new()) };
    static STATE: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Clears the regions of the previous frame.
///
/// The desktop calls this once per frame before it paints, so the snapshot always describes a single
/// coherent frame instead of accumulating duplicates.
pub fn begin_frame() {
    REGIONS.with(|regions| regions.borrow_mut().clear());
}

/// Records one interactive region of the current frame.
pub fn record(kind: &'static str, id: &str, rect: Rect) {
    REGIONS.with(|regions| {
        regions.borrow_mut().push(Region {
            kind,
            id: id.to_owned(),
            rect: [rect.min.x, rect.min.y, rect.width(), rect.height()],
        });
    });
}

/// Stores the state blob the host knows about (open screen, language, tile order).
pub fn set_state(json: impl Into<String>) {
    let json = json.into();
    STATE.with(|state| *state.borrow_mut() = json);
}

/// JSON snapshot of the last frame: `{"state": …, "regions": […]}`.
///
/// `state` carries whatever the host last handed to [`set_state`]; it is `null` before the first
/// frame. Every value is escaped, so the result is always valid JSON for the browser script.
pub fn snapshot() -> String {
    let state = STATE.with(|state| state.borrow().clone());
    let state = if state.is_empty() {
        "null".to_owned()
    } else {
        state
    };
    let regions = REGIONS.with(|regions| {
        regions
            .borrow()
            .iter()
            .map(|region| {
                format!(
                    "{{\"kind\":\"{}\",\"id\":\"{}\",\"rect\":[{},{},{},{}]}}",
                    escape(region.kind),
                    escape(&region.id),
                    region.rect[0],
                    region.rect[1],
                    region.rect[2],
                    region.rect[3]
                )
            })
            .collect::<Vec<_>>()
            .join(",")
    });
    format!("{{\"state\":{state},\"regions\":[{regions}]}}")
}

/// Escapes a string for a JSON string literal.
pub fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}
