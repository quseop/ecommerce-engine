use async_trait::async_trait;

#[async_trait]
pub trait PaymentRepository {
    async fn create_payment(&self) -> actix_web::Result<()>;
}