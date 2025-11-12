mod cart;
mod product;
mod event_bus;
mod fulfillment;
mod user;
mod app_state;


use std::sync::Arc;
use actix_web::{get, post, web::{self, Json, ServiceConfig}, Result};
use actix_web::middleware::Logger;
use actix_web::web::{post, Data};
use mongodb::{bson::doc, options::{ClientOptions, ServerApi, ServerApiVersion}, Client};
use serde::{Deserialize, Serialize};
use shuttle_actix_web::ShuttleActixWeb;
use sqlx::{FromRow, PgPool};
use sqlx::postgres::PgSeverity::Log;
use tokio::sync::broadcast;
use crate::app_state::app_state_factory::AppStates;
use crate::cart::api::cart_api::create_cart;
use crate::cart::repository::implementation::mongo_cart_repo::MongoCartRepo;
use crate::event_bus::Event;
use crate::fulfillment::order::api::order_api::create_order;
use crate::fulfillment::order::order_state::OrderAppState;
use crate::fulfillment::order::repository::implementation::postgres_order_repo::PostgresOrderRepo;
use crate::fulfillment::payment::payment_state::PaymentState;
use crate::fulfillment::payment::repository::implementation::postgres_payment_repo::PostgresPaymentRepo;
use crate::product::api::product_api::create_product;
use crate::product::product_state::ProductAppState;
use crate::product::repository::implementation::mongo_product_repo::MongoProductRepo;

const DB_NAME: &str = "agapao_db";
const COLL_NAME: &str = "products";

#[shuttle_runtime::main]
async fn main(
    #[shuttle_shared_db::Postgres] pool: PgPool,
) -> ShuttleActixWeb<impl FnOnce(&mut ServiceConfig) + Send + Clone + 'static> {

    let (tx, _rx) = broadcast::channel::<Event>(16);
    let event_bus = web::Data::new(tx.clone());



    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    
    let uri = std::env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb+srv://hello_db_user:TR9x9lRW6WpWEziw@agapao-cluster.cbigz2h.mongodb.net/?appName=agapao-cluster".into());
    let client = Client::with_uri_str(uri).await.expect("failed to connect");
    let app_states = AppStates::new(client, pool.clone(), event_bus);

    let payment_state = web::Data::new(
        PaymentState::new(
            Arc::new(
                PostgresPaymentRepo {
                    pool: pool.clone(),
                })
        )
    );

    tokio::spawn(PaymentState::start_payment_processor(payment_state ,tx.subscribe()));

    let config = move |cfg: &mut ServiceConfig| {
        cfg.service(
            web::scope("/api/v1/products")
                .wrap(Logger::default())
                .wrap(Logger::new("%a %{User-Agent}i %r %s %b %T"))
                .service(create_product)
                .app_data(app_states.product_state),

        );

        cfg.service(
            web::scope("/api/v1/carts")
                .wrap(Logger::default())
                .wrap(Logger::new("%a %{User-Agent}i %r %s %b %T"))
                .service(create_cart)
                .app_data(app_states.cart_state),
        );

        cfg.service(
            web::scope("/api/v1/orders")
                .wrap(Logger::default())
                .wrap(Logger::new("%a %{User-Agent}i %r %s %b %T"))
                .service(create_order)
                .app_data(app_states.order_state),
        );

    };

    Ok(config.into())
}

