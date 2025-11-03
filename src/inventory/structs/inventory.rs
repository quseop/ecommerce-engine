use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Inventory {
    pub id: String,
    pub product_id: String,
    pub variant_id: String,
    pub total_stock: i32,
    pub reserved_stock: i32,
    pub available_stock: i32,
}