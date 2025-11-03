use serde::{Deserialize, Serialize};
use sqlx::{Decode, Encode, Type};

#[derive(Deserialize, Serialize, Clone, Debug, Type, PartialEq, Eq,)]
pub enum ProductCategory {
    TShirt,
    Shirt,
    Jersey,
    Jacket,
    Dress,
    Skirt,
}

impl ProductCategory {
    pub fn to_string(&self) -> String {
        match self { 
            ProductCategory::TShirt => "TShirt".to_string(),
            ProductCategory::Shirt => "Shirt".to_string(),
            ProductCategory::Jersey => "Jersey".to_string(),
            ProductCategory::Jacket => "Jacket".to_string(),
            ProductCategory::Dress => "Dress".to_string(),
            ProductCategory::Skirt => "Skirt".to_string(),
        }
    }
    
    pub fn from_string(category: String) -> ProductCategory {
        match category.as_str() {
            "TShirt" => ProductCategory::TShirt,
            "Shirt" => ProductCategory::Shirt,
            "Jersey" => ProductCategory::Jersey,
            "Jacket" => ProductCategory::Jacket,
            "Dress" => ProductCategory::Dress,
            _ => ProductCategory::Skirt,
        }   
    }
}