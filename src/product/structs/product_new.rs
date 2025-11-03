use serde::{Deserialize, Serialize};
use crate::product::structs::category::ProductCategory;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ProductNew {
    pub label: String,
    pub price_cents: i64,
    pub size: Vec<String>,
    pub description: String,
    pub image_urls: Vec<String>,
    pub category: String,
}