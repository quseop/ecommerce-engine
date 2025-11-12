use serde::{Deserialize, Serialize};
use sqlx::{Decode, FromRow, Type};

#[derive(Serialize, Deserialize, Debug, Clone, Decode)]
pub enum PaymentStatus {
    PENDING,
    PAID,
    FAILED
}

impl PaymentStatus {
    pub fn to_string(&self) -> String {
        match self {
            PaymentStatus::PENDING => "PENDING".to_string(),
            PaymentStatus::PAID => "PAID".to_string(),
            PaymentStatus::FAILED => "FAILED".to_string(),
        }
    }
    
    pub fn from_string(status: &str) -> Self {
        match status.to_uppercase().as_str() {
            "PENDING" => PaymentStatus::PENDING,
            "PAID" => PaymentStatus::PAID,
            "FAILED" => PaymentStatus::FAILED,
            _ => panic!("Invalid status"),
        }
    }
}