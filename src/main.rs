mod user;
mod product;
mod cart;
mod state;
mod order;
mod internal_event_bus;

use actix_web::{error, get, post, web::{self, Json, ServiceConfig}, Result};
use actix_web::middleware::Logger;
use actix_web::web::post;
use serde::{Deserialize, Serialize};
use shuttle_actix_web::ShuttleActixWeb;
use sqlx::{FromRow, PgPool};
use sqlx::postgres::PgSeverity::Log;
use crate::cart::api::cart_api::create_cart;
use crate::product::api::product_api::{create_product};
use crate::product::product_state::ProductAppState;
use crate::product::repository::product_repo::ProductRepo;
use crate::state::{AppState};


#[shuttle_runtime::main]
async fn main(
    #[shuttle_shared_db::Postgres] pool: PgPool,
) -> ShuttleActixWeb<impl FnOnce(&mut ServiceConfig) + Send + Clone + 'static> {



    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("Failed to run migrations");


    let state = AppState::new(&pool);

    let config = move |cfg: &mut ServiceConfig| {
        cfg.service(
            web::scope("/api/v1/products")
                .wrap(Logger::default())
                .wrap(Logger::new("%a %{User-Agent}i %r %s %b %T"))
                .service(create_product)
                .app_data(state.product_state()),
        );

        cfg.service(
            web::scope("api/v1/carts")
                .wrap(Logger::default())
                .wrap(Logger::new("%a %{User-Agent}i %r %s %b %T"))
                .service(create_cart)
                .app_data(state.cart_state())
        );


    };

    Ok(config.into())
}

