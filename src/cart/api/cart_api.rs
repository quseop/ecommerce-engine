use actix_web::post;
use actix_web::web::Json;
pub(crate) use crate::cart::cart_state::CartAppState;
use crate::cart::repository::cart_repo::CartRepository;
use crate::cart::structs::cart::Cart;
use crate::cart::structs::dto::cart_new::CartNew;

#[post("/")]
pub async fn create_cart(
    state: actix_web::web::Data<CartAppState>,
    payload: Json<CartNew>
) -> actix_web::Result<Json<Cart>> {
    print!("Creating a new cart.");

    let cart = state
        .repo
        .create_cart(payload)
        .await?;

    Ok(Json(cart))
}