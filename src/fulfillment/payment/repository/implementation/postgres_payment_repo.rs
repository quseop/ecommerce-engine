use actix_web::error::ErrorInternalServerError;
use actix_web::web;
use sqlx::PgPool;
use crate::fulfillment::payment::repository::interface::payment_repo::PaymentRepository;
use crate::fulfillment::payment::models::domain::payment::{Payment, PaymentDB};
use crate::fulfillment::payment::models::dto::payment_new::PaymentNew;

#[derive(Clone)]
pub struct PostgresPaymentRepo {
    pub pool: PgPool
}

#[async_trait::async_trait]
impl PaymentRepository for PostgresPaymentRepo {
    async fn create_payment(&self, payment: web::Json<PaymentNew>) -> actix_web::Result<Payment> {
        let payment = Payment::new(&payment);


        let payment_from_db:PaymentDB = sqlx::query_as("INSERT INTO
            payments (id, order_id, method, amount_cents, currency, status, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING *
            ")
            .bind(&payment.id)
            .bind(&payment.order_id)
            .bind(&payment.method)
            .bind(&payment.amount_cents)
            .bind(&payment.currency)
            .bind(&payment.status.to_string())
            // .bind(&payment.transaction_id)
            .bind(&payment.created_at)
            .bind(&payment.updated_at)
            .fetch_one(&self.pool)
            .await
            .map_err(ErrorInternalServerError)?;



        Ok(Payment::from_db(&payment_from_db))
    }
}