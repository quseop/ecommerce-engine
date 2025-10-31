use uuid::Uuid;
use crate::cart::structs::cart_item::CartItem;
use crate::cart::structs::dto::cart_new::CartNew;
use crate::cart::structs::schema::cart_db::CartDB;

pub struct Cart {
    pub id: String,
    pub user_id: String,
    pub quantity: i32,
    pub total_amount_cents: i64,
    pub items: Vec<CartItem>,
}

impl Cart {
    pub fn new(new_cart: &CartNew) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            user_id: new_cart.user_id.clone(),
            quantity: new_cart.quantity,
            total_amount_cents: new_cart.total_amount_cents,
            items: new_cart.items.clone()
        }
    }

    pub fn to_db(&self) -> CartDB {
        CartDB {
            id: self.id.clone(),
            user_id: self.user_id.clone(),
            quantity: self.quantity,
            total_amount_cents: self.total_amount_cents,
        }
    }

    pub fn from_db(cart_db: CartDB, items: Vec<CartItem>) -> Self {
        Self {
            id: cart_db.id,
            user_id: cart_db.user_id,
            quantity: cart_db.quantity,
            total_amount_cents: cart_db.total_amount_cents,
            items: items.clone()
        }
    }
}

