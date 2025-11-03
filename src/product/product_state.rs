use std::sync::Arc;
use crate::product::repository::interface::repository::ProductRepository;

#[derive(Clone)]
pub struct ProductAppState {
    pub repo: Arc<dyn ProductRepository + Send + Sync>,
}


