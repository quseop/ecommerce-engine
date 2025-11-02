use actix_web::error::ErrorInternalServerError;
use actix_web::web;
use sqlx::PgPool;
use crate::cart::api::cart_api::CartAppState;
use crate::cart::repository::cart_repo::CartRepository;
use crate::product::product_state::ProductAppState;
use crate::product::repository::product_repo::ProductRepo;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
}

impl AppState {
    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone() }
    }
    
    pub fn product_state(&self) -> web::Data<ProductAppState> {
        web::Data::new(ProductAppState::new(ProductRepo::new(self.pool.clone())))
    }
    
    pub fn cart_state(&self) -> web::Data<CartAppState> {
        web::Data::new(CartAppState::new(CartRepository::new(self.pool.clone())))
    }
}