use chrono::Local;
use sqlx::FromRow;
use uuid::Uuid;
use crate::fulfillment::order::models::domain::order_item::OrderItem;
use crate::fulfillment::order::models::dto::order_new::OrderNew;
use crate::fulfillment::order::models::order_status::OrderStatus;

#[derive(Clone, FromRow)]
pub struct OrderDB {
    pub id: String,
    pub user_id: String,
    pub status: String,
    pub subtotal_cents: i64,
    pub tax_cents: i64,
    pub total: i64,
    pub notes: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, FromRow)]
pub struct Order {
    pub id: String,
    pub user_id: String,
    pub status: OrderStatus,
    pub items: Vec<OrderItem>,
    pub subtotal_cents: i64,
    pub tax_cents: i64,
    pub total: i64,
    pub notes: String,
    pub created_at: String,
    pub updated_at: String,
}

impl Order {
    pub fn new(order_new: &OrderNew)-> Self {
        let id: String = Uuid::new_v4().to_string();

        let order_items: Vec<OrderItem> = order_new
            .items
            .iter()
            .map( |item| {
                OrderItem {
                    id: Uuid::new_v4().to_string(),
                    order_id: id.clone(),
                    product_id: item.product_id.clone(),
                    quantity: item.quantity,
                    price_cents: item.price_cents,
                    total_cents: item.total_cents,
                    created_at: Local::now().to_string(),
                    updated_at: Local::now().to_string(),
                }
            })
            .collect();

        Self {
            id,
            user_id: order_new.user_id.clone(),
            status: OrderStatus::from_string(&order_new.status),
            items: order_items,
            subtotal_cents: order_new.subtotal_cents,
            tax_cents: order_new.tax_cents,
            total: order_new.total,
            notes: order_new.notes.clone(),
            created_at: Local::now().to_string(),
            updated_at: Local::now().to_string(),
        }
    }
}