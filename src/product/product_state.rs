use crate::product::repository::product_repo::ProductRepo;

#[derive(Clone)]
pub struct ProductAppState {
    pub repo: ProductRepo
}

impl ProductAppState {
    pub fn new(repo: ProductRepo) -> Self {
        Self { repo }
    }
}

