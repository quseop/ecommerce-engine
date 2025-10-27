use crate::product::structs::category::ProductCategory;

pub struct ProductDTO {
    pub id: String,
    pub label: String,
    pub price: i64,
    pub description: String,
    pub category: ProductCategory,
}

