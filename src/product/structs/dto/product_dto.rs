use serde::{Deserialize, Serialize};
use crate::product::structs::category::ProductCategory;

#[derive(sqlx::FromRow, Serialize, Deserialize)]
pub struct ProductDTO {
    pub id: String,
    pub label: String,
    pub price_cents: i64,
    pub description: String,
    pub category: String,
}

