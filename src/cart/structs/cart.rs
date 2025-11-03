use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::cart::structs::cart_item::CartItem;
use crate::cart::structs::dto::cart_new::CartNew;
use crate::cart::structs::schema::cart_db::CartDB;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Cart {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "_id", default)]
    pub id: Option<String>,
    pub user_id: String,
    pub quantity: i32,
    pub total_amount_cents: i64,
    pub items: Vec<CartItem>,
}

impl Cart {
    pub fn new(new_cart: &CartNew) -> Self {
        let id = Uuid::new_v4().to_string();

        let items: Vec<CartItem> = new_cart
            .items
            .iter()
            .map(|cart_item| CartItem {
                id: Uuid::new_v4().to_string(),
                cart_id: id.clone(),
                product_id: cart_item.product_id.clone(),
                quantity: cart_item.quantity,
                unit_price_cents: cart_item.unit_price_cents,
                total_cents: cart_item.total_cents,
            })
            .collect();
        
        Self {
            id: Some(id.clone()),
            user_id: new_cart.user_id.clone(),
            quantity: new_cart.quantity,
            total_amount_cents: new_cart.total_amount_cents,
            items: items.clone()
        }
    }

    pub fn to_db(&self) -> CartDB {

        CartDB {
            id: self.id.clone().unwrap().clone(),
            user_id: self.user_id.clone(),
            quantity: self.quantity,
            total_amount_cents: self.total_amount_cents,
        }
    }

    pub fn from_db(cart_db: CartDB, items: Vec<CartItem>) -> Self {
        Self {
            id: Some(cart_db.id),
            user_id: cart_db.user_id,
            quantity: cart_db.quantity,
            total_amount_cents: cart_db.total_amount_cents,
            items: items.clone()
        }
    }
}

