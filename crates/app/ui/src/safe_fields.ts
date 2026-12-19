//! Small DOM helpers for values that come from stored or user data.
//!
//! These helpers never build HTML strings. They create real DOM nodes and put every dynamic value
//! into `textContent`, so a value such as `<img onerror=...>` stays visible text.

/// Builds the visible `"<stock> <unit>"` label of a product stock pill.
export function makeStockLabel(stock: number, unit: string): HTMLSpanElement {
  const label = document.createElement("span");
  label.textContent = `${stock} ${unit}`;
  return label;
}
