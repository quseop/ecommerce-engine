use crate::cart::repository::cart_repo::CartRepository;

#[derive(Clone)]
pub struct CartAppState {
    pub repo: CartRepository
}

impl CartAppState {
    pub fn new(repo: CartRepository) -> Self {
        Self { repo }
    }
}