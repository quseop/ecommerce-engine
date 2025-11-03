#[derive()]
pub struct OrderNew {
    pub user_id: String,
    pub status: String,

    pub quantity: i32,
    pub total_amount_cents: i64,
    pub items: Vec<String>,
}