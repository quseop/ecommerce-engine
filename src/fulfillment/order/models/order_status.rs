use serde::{Deserialize, Serialize};

#[derive(Clone,Debug, Serialize, Deserialize)]
pub enum OrderStatus {
    PENDING,
    PROCESSING,
    COMPLETED,
    CANCELED,
}

impl OrderStatus {
    pub fn from_string(status: &String) -> Self {
        match status.to_lowercase().as_str() {
            "pending" => OrderStatus::PENDING,
            "processing" => OrderStatus::PROCESSING,
            "completed" => OrderStatus::COMPLETED,
            "canceled" => OrderStatus::CANCELED,
            _ => panic!("Invalid order status"),
        }
    }

    pub fn to_string(&self) -> String {
        match self {
            OrderStatus::PENDING => "pending".to_string(),
            OrderStatus::PROCESSING => "processing".to_string(),
            OrderStatus::COMPLETED => "completed".to_string(),
            OrderStatus::CANCELED => "canceled".to_string(),
        }
    }
}