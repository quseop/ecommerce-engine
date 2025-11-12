use async_trait::async_trait;
use sqlx::PgPool;
use crate::fulfillment::shipping::models::shipping::{Shipping, ShippingNew};
use crate::fulfillment::shipping::repository::interface::shipping_repo::ShippingRepository;

pub struct PostgresShippingRepo {
    pub repo: PgPool
}
#[async_trait]
impl ShippingRepository for PostgresShippingRepo {
    async fn add_shipping(&self, shipping: ShippingNew) -> actix_web::Result<Shipping> {
        todo!()
    }
}