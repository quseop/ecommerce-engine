use crate::cart::structs::dto::cart_item_new::CartItemNew;

#[derive(serde::Deserialize, serde::Serialize)]
pub struct CartNew {
    pub user_id: String,
    pub quantity: i32,
    pub total_amount_cents: i64,
    pub items: Vec<CartItemNew>
}