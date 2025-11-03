use actix_web::web::Json;
use async_trait::async_trait;
use crate::cart::structs::cart::Cart;
use crate::cart::structs::dto::cart_new::CartNew;

#[async_trait]
pub trait CartRepository {
    async fn create_cart(&self, new_cart: Json<CartNew>) -> actix_web::Result<Cart>;
}