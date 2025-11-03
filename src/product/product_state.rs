use std::sync::Arc;
use crate::product::repository::base::repository::Repository;

#[derive(Clone)]
pub struct ProductAppState {
    pub repo: Arc<dyn Repository + Send + Sync>,
}


