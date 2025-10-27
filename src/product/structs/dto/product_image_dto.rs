use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct ProductImageDTO {
    pub id: String,
    pub product_id: String,
    pub image_url: String,
}