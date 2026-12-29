//! Stocktaking: counted quantities against the book stock become journal corrections.
//!
//! A shortage is booked from the physical warehouse to the inventory-loss location, a surplus from
//! the vendor side into the warehouse. A count without a difference books nothing. The correction
//! keeps the counted quantity as the new warehouse stock.

use crate::domain::stock::{StockJournalEntry, StockLocation};
use uuid::Uuid;

/// One counted article: the book stock before the count and the quantity found on the shelf.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InventoryCount {
    /// Book stock in whole units when the count was opened.
    pub book_stock: i64,
    /// Quantity the user counted on the shelf.
    pub counted_stock: i64,
}

impl InventoryCount {
    /// Creates a count line; a negative counted quantity is rejected by [`Self::validate`].
    pub fn new(book_stock: i64, counted_stock: i64) -> Self {
        Self {
            book_stock,
            counted_stock,
        }
    }

    /// Signed correction applied to the warehouse stock (`counted - book`).
    pub fn difference(&self) -> i64 {
        self.counted_stock - self.book_stock
    }

    /// Rejects negative counted quantities.
    pub fn validate(&self) -> Result<(), String> {
        if self.counted_stock < 0 {
            return Err("stock_count_negative".to_string());
        }
        Ok(())
    }

    /// Journal row that brings the book stock to the counted quantity.
    ///
    /// Returns `None` when the count matches the book stock. The caller supplies the product, the
    /// document reference (for example `Inventur 29.12.2026`), an optional note and the timestamp.
    pub fn entry(
        &self,
        product_id: Uuid,
        reference: &str,
        notes: Option<&str>,
        now: i64,
    ) -> Option<StockJournalEntry> {
        let difference = self.difference();
        if difference == 0 {
            return None;
        }
        let (source_location, dest_location, quantity) = if difference > 0 {
            (StockLocation::Vendors, StockLocation::Warehouse, difference)
        } else {
            (
                StockLocation::Warehouse,
                StockLocation::InventoryLoss,
                -difference,
            )
        };
        Some(StockJournalEntry {
            id: Uuid::new_v4(),
            product_id,
            product_name: None,
            product_sku: None,
            quantity,
            source_location,
            dest_location,
            reference: reference.trim().to_string(),
            notes: notes
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(str::to_string),
            created_at: now,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortage_books_from_the_warehouse_to_inventory_loss() {
        let id = Uuid::new_v4();
        let entry = InventoryCount::new(10, 7)
            .entry(id, "Inventur 29.12.2026", Some("Regal A"), 42)
            .expect("entry");
        assert_eq!(entry.quantity, 3);
        assert_eq!(entry.source_location, StockLocation::Warehouse);
        assert_eq!(entry.dest_location, StockLocation::InventoryLoss);
        assert_eq!(entry.stock_delta(), -3);
        assert_eq!(entry.reference, "Inventur 29.12.2026");
        assert_eq!(entry.notes.as_deref(), Some("Regal A"));
        assert_eq!(entry.created_at, 42);
        assert!(entry.validate().is_ok());
    }

    #[test]
    fn surplus_books_from_vendors_into_the_warehouse() {
        let entry = InventoryCount::new(4, 9)
            .entry(Uuid::new_v4(), "Inventur 29.12.2026", None, 42)
            .expect("entry");
        assert_eq!(entry.quantity, 5);
        assert_eq!(entry.source_location, StockLocation::Vendors);
        assert_eq!(entry.dest_location, StockLocation::Warehouse);
        assert_eq!(entry.stock_delta(), 5);
        assert!(entry.notes.is_none());
    }

    #[test]
    fn matching_count_books_nothing_and_negative_counts_are_rejected() {
        assert!(InventoryCount::new(5, 5)
            .entry(Uuid::new_v4(), "Inventur", None, 1)
            .is_none());
        assert_eq!(
            InventoryCount::new(5, -1).validate(),
            Err("stock_count_negative".to_string())
        );
        assert_eq!(InventoryCount::new(5, 2).difference(), -3);
        assert_eq!(InventoryCount::new(2, 5).difference(), 3);
    }
}
