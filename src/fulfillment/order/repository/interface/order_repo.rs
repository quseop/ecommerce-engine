use crate::fulfillment::order::models::domain::order::Order;
use crate::fulfillment::order::models::dto::order_new::OrderNew;

#[async_trait::async_trait]
pub trait  OrderRepository {
    async fn create_order(&self, new_order: OrderNew) -> actix_web::Result<Order>;
}