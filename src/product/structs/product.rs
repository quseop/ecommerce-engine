use serde::{Serialize, Deserialize};
use uuid::Uuid;
use crate::product::structs::category::ProductCategory;
use crate::product::structs::dto::product_dto::ProductDTO;
use crate::product::structs::dto::product_image_dto::ProductImageDTO;
use crate::product::structs::dto::product_size_dto::ProductSizeDTO;
use crate::product::structs::product_new::ProductNew;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Product {
    pub id: String,
    pub label: String,
    pub price_cents: i64,
    pub size: Vec<String>,
    pub description: String,
    pub image_urls: Vec<String>,
    pub category: ProductCategory,
}

impl Product {
    pub fn new(new_product: &ProductNew) -> Self {
        let p_category = ProductCategory::from_string(new_product.category.clone());
        Self {
            id: Uuid::new_v4().to_string(),
            label: new_product.label.clone(),
            price_cents: new_product.price_cents.clone(),
            size: new_product.size.clone(),
            description: new_product.description.clone(),
            image_urls: new_product.image_urls.clone(),
            category: p_category,
        }
    }

    pub fn to_dto(&self) -> ProductDTO {
        ProductDTO {
            id: self.id.clone(),
            label: self.label.clone(),
            price_cents: self.price_cents.clone(),
            description: self.description.clone(),
            category: self.category.to_string(),
        }
    }

    pub fn to_image_dto(&self) -> Vec<ProductImageDTO> {
        self.image_urls
            .iter()
            .map(|url| ProductImageDTO {
                id: Uuid::new_v4().to_string(),
                product_id: self.id.clone(),
                image_url: url.clone(),
            })
            .collect()
    }

    pub fn to_size_dto(&self) -> Vec<ProductSizeDTO> {
        self.size
            .iter()
            .map(|size| ProductSizeDTO {
                id: Uuid::new_v4().to_string(),
                product_id: self.id.clone(),
                size_value: size.clone(),
            })
            .collect()
    }

    pub fn from_dto(product_dto: &ProductDTO, image_dto: &Vec<ProductImageDTO>, size_dto: &Vec<ProductSizeDTO>) -> Product {
        let images: Vec<String> = image_dto
            .iter()
            .map(|image| image.image_url.clone())
            .collect();

        let sizes: Vec<String> = size_dto
            .iter()
            .map(|size| size.size_value.clone())
            .collect();

        Product {
            id: product_dto.id.clone(),
            label: product_dto.label.clone(),
            price_cents: product_dto.price_cents.clone(),
            size: sizes.clone(),
            description: product_dto.description.clone(),
            image_urls: images.clone(),
            category: ProductCategory::from_string(product_dto.category.clone()),
        }
    }
}
