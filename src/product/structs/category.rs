use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone, Debug)]
pub enum ProductCategory {
    TShirt,
    Shirt,
    Jersey,
    Jacket,
    Dress,
    Skirt,
}