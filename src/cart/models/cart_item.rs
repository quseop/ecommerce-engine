use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, sqlx::FromRow, Serialize, Deserialize)]
pub struct CartItem {
    pub id: String,
    pub cart_id: String,
    pub product_id: String,
    pub unit_price_cents: i64,
    pub quantity: i32,
    pub total_cents: i64,
}