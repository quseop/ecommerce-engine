use std::sync::Arc;
use crate::payment::repository::interface::payment_repo::PaymentRepository;

#[derive(Clone)]
pub struct PaymentState {
    pub repo: Arc<dyn PaymentRepository + Send + Sync>,
}