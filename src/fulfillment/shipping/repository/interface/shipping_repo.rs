use async_trait::async_trait;
use crate::fulfillment::shipping::models::shipping::{Shipping, ShippingNew};

#[async_trait]
pub trait ShippingRepository {
    async fn add_shipping(&self, shipping: ShippingNew) -> actix_web::Result<Shipping>;
}