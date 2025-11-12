use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentNew {
    pub order_id: String,
    pub method: String,
    pub amount_cents: i64,
    pub currency: String,
    pub status: String,
}


