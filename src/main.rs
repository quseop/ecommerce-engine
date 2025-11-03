mod user;
mod product;
mod cart;
mod order;
mod internal_event_bus;
mod inventory;

use std::sync::Arc;
use actix_web::{error, get, post, web::{self, Json, ServiceConfig}, Result};
use actix_web::middleware::Logger;
use actix_web::web::{post, Data};
use mongodb::{bson::doc, options::{ClientOptions, ServerApi, ServerApiVersion}, Client};
use serde::{Deserialize, Serialize};
use shuttle_actix_web::ShuttleActixWeb;
use sqlx::{FromRow, PgPool};
use sqlx::postgres::PgSeverity::Log;
use crate::cart::api::cart_api::create_cart;
use crate::product::api::product_api::{create_product};
use crate::product::product_state::ProductAppState;
use crate::product::repository::mongo_product_repo::MongoProductRepo;
use crate::product::repository::postgres_product_repo::PostgresProductRepo;

const DB_NAME: &str = "agapao_db";
const COLL_NAME: &str = "products";

#[shuttle_runtime::main]
async fn main(
    #[shuttle_shared_db::Postgres] pool: PgPool,
) -> ShuttleActixWeb<impl FnOnce(&mut ServiceConfig) + Send + Clone + 'static> {
    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    
    let uri = std::env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb+srv://hello_db_user:TR9x9lRW6WpWEziw@agapao-cluster.cbigz2h.mongodb.net/?appName=agapao-cluster".into());
    let client = Client::with_uri_str(uri).await.expect("failed to connect");
    
    let mongo_repo = Arc::new(
        MongoProductRepo {
            client: web::Data::new(client),
            db: DB_NAME.to_string(),
            collection: COLL_NAME.to_string()
        }
    );
    let postgres_repo = Arc::new(
        PostgresProductRepo { pg_pool: pool }
    );

    let state = web::Data::new(ProductAppState {
        repo: postgres_repo
    });

    let config = move |cfg: &mut ServiceConfig| {
        cfg.service(
            web::scope("/api/v1/products")
                .wrap(Logger::default())
                .wrap(Logger::new("%a %{User-Agent}i %r %s %b %T"))
                .service(create_product)
                .app_data(state),
        );


    };

    Ok(config.into())
}

