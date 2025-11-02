#[derive(serde::Deserialize, serde::Serialize)]
pub struct CartItemNew {
    pub product_id: String,
    pub unit_price_cents: i64,
    pub quantity: i32,
    pub total_cents: i64,
}