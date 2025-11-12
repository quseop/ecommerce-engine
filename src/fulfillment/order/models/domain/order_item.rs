use sqlx::FromRow;


#[derive(Clone, FromRow)]
pub struct OrderItem {
    pub id: String,
    pub order_id: String,
    pub product_id: String,
    pub quantity: i32,
    pub price_cents: i64,
    pub total_cents: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl OrderItem {
    pub fn new(
        id: String,
        order_id: String,
        product_id: String,
        quantity: i32,
        price_cents: i64,
        total_cents: i64,
        created_at: String,
        updated_at: String,
    ) -> Self {
        Self {
            id,
            order_id,
            product_id,
            quantity,
            price_cents,
            total_cents,
            created_at,
            updated_at
        }
    }

    // pub fn from_new(order_item_new: &OrderItemNew) -> Self {
    //     OrderItem::new(
    //         Uuid::new_v4().to_string(),
    //         order_item_new.order_id.clone(),
    //         order_item_new.product_id.clone(),
    //         order_item_new.quantity,
    //         order_item_new.price_cents,
    //         order_item_new.total_cents,
    //         chrono::Local::now().to_string(),
    //         chrono::Local::now().to_string(),
    //     )
    // }
}