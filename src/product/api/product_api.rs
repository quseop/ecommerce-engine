use actix_web::{post, web, Result};
use actix_web::web::Json;
use crate::product::product_state::ProductAppState;
use crate::product::models::product::Product;
use crate::product::models::product_new::ProductNew;

#[post("/")]
pub async fn create_product(
    state: web::Data<ProductAppState>,
    payload: Json<ProductNew>,
) -> Result<Json<Product>> {

    log::info!("Creating product");

    let product = state
        .repo
        .add_product(payload)
        .await?;

    Ok(Json(product))
}
