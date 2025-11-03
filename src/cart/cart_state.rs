use std::sync::Arc;
use crate::cart::repository::interface::cart_repo::CartRepository;

#[derive(Clone)]
pub struct CartAppState {
    pub repo: Arc<dyn CartRepository + Send + Sync>,   
}

impl CartAppState {
    pub fn new(repo: Arc<dyn CartRepository + Send + Sync>) -> Self {
        Self { repo }
    }
}