#[derive(sqlx::FromRow, sqlx::Type)]
pub struct CartDB {
    pub id: String,
    pub user_id: String,
    pub quantity: i32,
    pub total_amount_cents: i64,
}