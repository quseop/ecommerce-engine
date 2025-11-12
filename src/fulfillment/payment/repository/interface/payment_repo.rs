use actix_web::web;
use async_trait::async_trait;
use crate::fulfillment::payment::models::domain::payment::Payment;
use crate::fulfillment::payment::models::dto::payment_new::PaymentNew;

#[async_trait]
pub trait PaymentRepository {
    async fn create_payment(&self, payment: web::Json<PaymentNew>) -> actix_web::Result<Payment>;
}