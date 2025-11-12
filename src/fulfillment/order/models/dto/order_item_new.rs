use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct OrderItemNew {
    pub product_id: String,
    pub quantity: i32,
    pub price_cents: i64,
    pub total_cents: i64,
}