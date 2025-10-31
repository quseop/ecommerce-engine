mod user;
mod product;
mod cart;

use actix_web::{
    error, get,
    post,
    web::{self, Json, ServiceConfig},
    Result,
};
use actix_web::middleware::Logger;
use serde::{Deserialize, Serialize};
use shuttle_actix_web::ShuttleActixWeb;
use sqlx::{FromRow, PgPool};
use crate::product::api::product_api::{create_product, ProductAppState};
use crate::product::repository::product_repo::ProductRepo;

#[derive(Clone)]
struct AppState {
    pool: PgPool,
}

#[shuttle_runtime::main]
async fn main(
    #[shuttle_shared_db::Postgres] pool: PgPool,
) -> ShuttleActixWeb<impl FnOnce(&mut ServiceConfig) + Send + Clone + 'static> {
    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    let repo = ProductRepo::new(pool);
    let state = web::Data::new(ProductAppState { repo });

    let config = move |cfg: &mut ServiceConfig| {
        cfg.service(
            web::scope("/products")
                .wrap(Logger::default())
                .service(create_product)
                .app_data(state.clone()),
        );
    };

    Ok(config.into())
}

