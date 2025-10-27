use sqlx::PgPool;
use crate::product::structs::product::Product;
use crate::product::structs::product_new::ProductNew;
use actix_web::{web::Json, Result};
use crate::product::structs::dto::product_dto::ProductDTO;

pub struct ProductRepo {
    pg_pool: PgPool
}

impl ProductRepo {
    pub fn new(pg_pool: PgPool) -> Self {
        Self { pg_pool }
    }

    pub async fn add_transactions(&self, new_product: Json<ProductNew>) -> () {
        let product:Product = Product::new(&new_product);
        let to_insert: ProductDTO = product.into();
    }


}