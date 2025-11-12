use actix_web::{post, web};
use actix_web::web::Json;
use crate::fulfillment::payment::payment_state::PaymentState;
use crate::fulfillment::payment::models::domain::payment::Payment;
use crate::fulfillment::payment::models::dto::payment_new::PaymentNew;

#[post("/")]
pub async fn create_payment(
    state: web::Data<PaymentState>,
    payload: Json<PaymentNew>
) -> actix_web::Result<Json<Payment>> {
    log::info!("Adding payment transaction");
    let payment = state.repo.create_payment(payload).await?;
    Ok(Json(payment))
}