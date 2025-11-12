use chrono::{Local, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Serialize, Deserialize)]
pub struct Shipping {
    pub id: String,
    pub order_id: String,
    pub cost_cents: String,
    pub status: ShippingStatus,
    pub tracking_number: String,
    pub address: String,
    pub created_at: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ShippingNew {
    pub order_id: String,
    pub cost_cents: String,
    pub status: String,
    pub tracking_number: String,
    pub address: String,

}

impl Shipping {
    pub fn new(
        order_id: String,
        cost_cents: String,
        status: ShippingStatus,
        tracking_number: String,
        address: String
    ) -> Shipping {
        Shipping {
            id: Uuid::new_v4().to_string(),
            order_id,
            cost_cents,
            status,
            tracking_number,
            address,
            created_at: Local::now().to_string(),
        }
    }

    pub fn from_new(shipping: ShippingNew) -> Shipping {
        Shipping::new(
            shipping.order_id,
            shipping.cost_cents,
            ShippingStatus::from_str(&shipping.status).unwrap(),
            shipping.tracking_number,
            shipping.address,
        )
    }
}

// ------------------------- ENUM -----------------------------
#[derive(Clone, Serialize, Deserialize)]
pub enum ShippingStatus {
    PENDING,
    SHIPPED,
    DELIVERED,
}

impl ShippingStatus {
    pub fn as_str(&self) -> &str {
        match self {
            ShippingStatus::PENDING => "PENDING",
            ShippingStatus::SHIPPED => "SHIPPED",
            ShippingStatus::DELIVERED => "DELIVERED",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "PENDING" => Some(ShippingStatus::PENDING),
            "SHIPPED" => Some(ShippingStatus::SHIPPED),
            "DELIVERED" => Some(ShippingStatus::DELIVERED),
            _ => None,
        }
    }
}