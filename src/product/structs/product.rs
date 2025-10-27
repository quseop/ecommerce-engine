use serde::{Serialize, Deserialize};
use uuid::Uuid;
use crate::product::structs::category::ProductCategory;
use crate::product::structs::dto::product_dto::ProductDTO;
use crate::product::structs::dto::product_image_dto::ProductImageDTO;
use crate::product::structs::product_new::ProductNew;

#[derive(Serialize, Deserialize)]
pub struct Product {
    pub id: String,
    pub label: String,
    pub price: i64,
    pub size: Vec<String>,
    pub description: String,
    pub image_urls: Vec<String>,
    pub category: ProductCategory,
}

impl Product {
    pub fn new(new_product: &ProductNew) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            label: new_product.label.clone(),
            price: new_product.price.clone(),
            size: new_product.size.clone(),
            description: new_product.description.clone(),
            image_urls: new_product.image_urls.clone(),
            category: new_product.category.clone(),
        }
    }

    pub fn to_dto(&self) -> ProductDTO {
        ProductDTO {
            id: self.id.clone(),
            label: self.label.clone(),
            price: self.price.clone(),
            description: self.description.clone(),
            category: self.category.clone(),
        }
    }

    pub fn to_image_dto(&self) -> ProductImageDTO {
        ProductImageDTO {
            id: Uuid::new_v4().to_string(),
            product_id: self.id.clone(),
            image_url: self.image_urls.clone()[0].clone(),
        }
    }
}