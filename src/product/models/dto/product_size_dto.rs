use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct ProductSizeDTO {
    pub id: String,
    pub product_id: String,
    pub size_value: String,
}