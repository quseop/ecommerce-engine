use actix_web::{web::Json, Result};
use actix_web::web::Data;
use async_trait::async_trait;
use mongodb::Client;
use crate::product::repository::interface::repository::{ProductRepository};
use crate::product::models::product::Product;
use crate::product::models::product_new::ProductNew;

#[derive(Clone)]
pub struct MongoProductRepo {
    pub client: Data<Client>,
    pub db: String,
    pub collection: String,
}

// Implementation
#[async_trait]
impl ProductRepository for MongoProductRepo {

    async fn add_product(&self, new_product: Json<ProductNew>) -> Result<Product> {
        let collection = self.client.database(&self.db).collection(&self.collection);
        let product: Product = Product::new(&new_product);

        let result = collection.insert_one(product.clone()).await;

        match result {
            Ok(_) => Ok(product),
            Err(err) => Err(
                actix_web::error::ErrorInternalServerError(err.to_string())
            )
        }
    }
}