use std::sync::Arc;
use actix_web::web;
use actix_web::web::Json;
use sqlx::PgPool;
use tokio::sync::broadcast::Receiver;
use crate::event_bus::{Event, OrderCreatedEvent};
use crate::fulfillment::payment::models::domain::payment::Payment;
use crate::fulfillment::payment::models::dto::payment_new::PaymentNew;
use crate::fulfillment::payment::repository::interface::payment_repo::PaymentRepository;

#[derive(Clone)]
pub struct PaymentState {
    pub repo: Arc<dyn PaymentRepository + Send + Sync>,
}

impl PaymentState {
    pub fn new(repo: Arc<dyn PaymentRepository + Send + Sync>) -> Self {
        Self { repo }
    }

    pub async fn make_payment(&self) -> actix_web::Result<Payment> {
        // todo: logic to integrate to a payment gateway
        // todo: record or update payment in database with repo...
        todo!()
    }

    pub async fn start_payment_processor(state: web::Data<PaymentState>, mut receiver: Receiver<Event>) {
        log::info!("Starting payment processor, awaiting events...");
        while let Ok(event) = receiver.recv().await {
            log::info!("Received event: {:?}", event);
            match event {
                Event::OrderCreated(event) => {
                    let payment_new = PaymentNew {
                        order_id: event.order_id.clone(),
                        amount_cents: event.amount,
                        currency: "ZAR".to_string(),
                        method: "credit_card".to_string(),
                        status: "pending".to_string(),
                    };
                    
                    Self::handle_order_created(event).await;
                    let payment = state.repo.create_payment(Json(payment_new)).await;
                    log::info!("Pending Payment created for order_id: {}", payment.unwrap().order_id.clone());
                }
            }
        }
    }

    pub async fn handle_order_created(event: OrderCreatedEvent) {
        log::info!("Payment module received OrderCreated event for order_id: {}", event.order_id);
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        log::info!(
            "Payment initiated for order_id: {} with amount: {}",
            event.order_id, event.amount
        );
    }
}