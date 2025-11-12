use std::sync::Arc;
use actix_web::web;
use crate::event_bus::EventBus;
use crate::fulfillment::order::repository::interface::order_repo::OrderRepository;

pub struct OrderAppState {
    pub repo: Arc<dyn OrderRepository + Send + Sync>,
    pub event_bus: web::Data<EventBus>
}