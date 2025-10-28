use actix_web::{post, web, Result};
use actix_web::web::Json;


use crate::product::repository::product_repo::ProductRepo;
use crate::product::structs::product::Product;
use crate::product::structs::product_new::ProductNew;

pub struct ProductAppState {
    pub repo: ProductRepo
}

#[post("/")]
pub async fn create_product(
    state: web::Data<ProductAppState>,
    payload: Json<ProductNew>,
) -> Result<Json<Product>> {

    log::info!("Creating product");

    let product = state
        .repo
        .add_transactions(payload)
        .await?;

    Ok(Json(product))
}
