use serde::{Deserialize, Serialize};
use crate::fulfillment::order::models::dto::order_item_new::OrderItemNew;

#[derive(Clone, Serialize, Deserialize)]
pub struct OrderNew {
    pub user_id: String,
    pub status: String,
    pub items: Vec<OrderItemNew>,
    pub subtotal_cents: i64,
    pub tax_cents: i64,
    pub total: i64,
    pub notes: String,
}