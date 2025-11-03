use actix_web::error::ErrorInternalServerError;
use actix_web::web::Json;
use async_trait::async_trait;
use futures::future::try_join_all;
use sqlx::PgPool;
use crate::cart::repository::interface::cart_repo::CartRepository;
use crate::cart::structs::cart::Cart;
use crate::cart::structs::cart_item::CartItem;
use crate::cart::structs::dto::cart_new::CartNew;
use crate::cart::structs::schema::cart_db::CartDB;

#[derive(Clone)]
pub struct PostgresCartRepository {
    pool: PgPool
}

#[async_trait]
impl CartRepository for PostgresCartRepository {
    
    async fn create_cart(&self, new_cart: Json<CartNew>) -> actix_web::Result<Cart> {
        let cart = Cart::new(&new_cart);
        let cart_to_db = cart.to_db();

        let items_to_db = cart.items.clone();

        let cart_from_db: CartDB = sqlx::query_as("
            INSERT INTO carts(id, user_id, quantity, total_amount_cents)
            VALUES ($1, $2, $3, $4) RETURNING *
        ")
            .bind(&cart_to_db.id)
            .bind(&cart_to_db.user_id)
            .bind(&cart_to_db.quantity)
            .bind(&cart_to_db.total_amount_cents)
            .fetch_one(&self.pool)
            .await
            .map_err(ErrorInternalServerError)?;

        let items_from_db : Vec<CartItem> = try_join_all(
            items_to_db.iter().map(|item| {
                sqlx::query_as(
                    "INSERT INTO cart_items(id, cart_id, product_id, quantity, unit_price_cents, total_cents)
                     VALUES ($1, $2, $3, $4, $5, $6)
                     RETURNING *",
                )
                    .bind(&item.id)
                    .bind(&item.cart_id)
                    .bind(&item.product_id)
                    .bind(&item.quantity)
                    .bind(&item.unit_price_cents)
                    .bind(&item.total_cents)
                    .fetch_one(&self.pool)
            })
        )
            .await
            .map_err(ErrorInternalServerError)?;
        
        let cart = Cart::from_db(cart_from_db, items_from_db);
        
        Ok(cart)
    }
}