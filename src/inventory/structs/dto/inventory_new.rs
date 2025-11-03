use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct InventoryNew {
    pub product_id: String,
    pub variant_id: String,
    pub total_stock: i32,
    pub reserved_stock: i32,
    pub available_stock: i32,
}