pub mod app_state_factory {
    use super::*;
    use actix_web::web;
    use mongodb::Client as MongoClient;
    use sqlx::PgPool;
    use std::sync::Arc;
    use actix_web::web::Data;
    use crate::cart;
    use crate::cart::repository::implementation::mongo_cart_repo::MongoCartRepo;
    use crate::event_bus::EventBus;
    use crate::fulfillment::order::order_state::OrderAppState;
    use crate::fulfillment::order::repository::implementation::postgres_order_repo::PostgresOrderRepo;
    use crate::fulfillment::payment::payment_state::PaymentState;
    use crate::fulfillment::payment::repository::implementation::postgres_payment_repo::PostgresPaymentRepo;
    use crate::product::product_state::ProductAppState;
    use crate::product::repository::implementation::mongo_product_repo::MongoProductRepo;


    const DB_NAME: &str = "agapao_db";
    const COLL_NAME: &str = "products";

    pub struct AppStates {
        pub product_state: web::Data<ProductAppState>,
        pub cart_state: web::Data<cart::cart_state::CartAppState>,
        pub order_state: web::Data<OrderAppState>,
        pub payment_state: web::Data<PaymentState>,
    }

    impl AppStates {
        pub fn new(mongo_client: MongoClient, pg_pool: PgPool, event_bus: Data<EventBus>) -> Self {
            let product_state = web::Data::new(ProductAppState {
                repo: Arc::new(MongoProductRepo {
                    client: web::Data::new(mongo_client.clone()),
                    db: DB_NAME.to_string(),
                    collection: COLL_NAME.to_string(),
                }),
            });

            let cart_state = web::Data::new(cart::cart_state::CartAppState {
                repo: Arc::new(MongoCartRepo::new(
                    web::Data::new(mongo_client),
                    DB_NAME.to_string(),
                )),
            });

            let order_state = web::Data::new(OrderAppState {
                repo: Arc::new(PostgresOrderRepo::new(pg_pool.clone())),
                event_bus,
            });

            let payment_state = web::Data::new(
                PaymentState::new(
                    Arc::new(
                        PostgresPaymentRepo {
                            pool: pg_pool.clone(),
                        })
                )
            );

            Self {
                product_state,
                cart_state,
                order_state,
                payment_state
            }
        }
    }
}