use actix_web::web;
use actix_web::web::Json;
use async_trait::async_trait;
use mongodb::Client;
use crate::cart::repository::interface::cart_repo::CartRepository;
use crate::cart::structs::cart::Cart;
use crate::cart::structs::dto::cart_new::CartNew;

#[derive(Clone)]
pub struct MongoCartRepo {
    pub client: web::Data<Client>,
    pub db: String,
    pub collection: String,
}

#[async_trait]
impl CartRepository for MongoCartRepo {
    async fn create_cart(&self, new_cart: Json<CartNew>) -> actix_web::Result<Cart> {
        let collection = self.client.database(&self.db).collection(&self.collection);
        let cart = Cart::new(&new_cart);

        let result = collection.insert_one(cart.clone()).await;

        match result {
            Ok(_) => Ok(cart),
            Err(err) => Err(
                actix_web::error::ErrorInternalServerError(err.to_string())
            )
        }
    }
}

impl MongoCartRepo {
    pub fn new(client: web::Data<Client>, db: String) -> Self {
        Self {
            client,
            db,
            collection: "carts".to_string(),
        }
    }
}