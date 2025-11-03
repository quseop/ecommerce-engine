use actix_web::web::Json;
use async_trait::async_trait;
use crate::product::structs::product::Product;
use crate::product::structs::product_new::ProductNew;

#[async_trait]
pub trait ProductRepository {
    async fn add_product(&self, new_product: Json<ProductNew>) -> actix_web::Result<Product>;
}
