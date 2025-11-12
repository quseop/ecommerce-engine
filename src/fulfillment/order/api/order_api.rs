use actix_web::{post, web};
use actix_web::web::{Json, JsonBody};
use futures::SinkExt;
use crate::event_bus::{Event, OrderCreatedEvent};
use crate::fulfillment::order::models::dto::order_new::OrderNew;
use crate::fulfillment::order::order_state::OrderAppState;

#[post("/")]
pub async fn create_order(
    state: web::Data<OrderAppState>,
    payload: Json<OrderNew>,
) -> actix_web::Result<Json<String>> {

    log::info!("Creating order...");

    let order = state
        .repo
        .create_order(payload.into_inner())
        .await?;

    let order_event = OrderCreatedEvent {
        order_id: order.id.clone(),
        user_id: order.user_id,
        amount: order.total
    };

    if let Err(e) = state
        .event_bus
        .send(Event::OrderCreated(order_event)) {
        eprintln!("Failed to send event: {}", e);
        // Handle error, e.g., rollback transaction or log for further investigation
    }

    Ok(Json(order.id))
}