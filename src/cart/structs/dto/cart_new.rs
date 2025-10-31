use crate::cart::structs::cart_item::CartItem;

#[derive(serde::Deserialize, serde::Serialize)]
pub struct CartNew {
    pub user_id: String,
    pub quantity: i32,
    pub total_amount_cents: i64,
    pub items: Vec<CartItem>
}