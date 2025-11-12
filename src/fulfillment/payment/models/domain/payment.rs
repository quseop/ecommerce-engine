use chrono::{Local, Utc};
use sqlx::FromRow;
use uuid::Uuid;
use crate::fulfillment::order::models::domain::order::Order;
use crate::fulfillment::payment::models::dto::payment_new::PaymentNew;
use crate::fulfillment::payment::models::payment_status::PaymentStatus;

#[derive(Debug, Clone, FromRow ,serde::Serialize, serde::Deserialize)]
pub struct Payment {
    pub id: String,
    pub order_id: String,
    pub method: String,
    pub amount_cents: i64,
    pub currency: String,
    pub status: PaymentStatus,
    pub created_at: String,
    pub updated_at: String,
}

impl Payment {
    pub fn new(new_payment: &PaymentNew) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            order_id: new_payment.order_id.clone(), // todo: change to order_id from OrderNew
            method: new_payment.method.clone(),
            amount_cents: new_payment.amount_cents.clone(),
            currency: new_payment.currency.clone(),
            status: PaymentStatus::from_string(&new_payment.status.clone()),
            created_at: Local::now().to_string(),
            updated_at: Local::now().to_string(),
        }
    }
    
    pub fn pending(order_id: String, amount_cents: i64) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            order_id,
            method: "Debit".to_string(),
            amount_cents,
            currency: "ZAR".to_string(),
            status: PaymentStatus::PENDING,
            created_at: Local::now().to_string(),
            updated_at: Local::now().to_string(),
        }
    }
    
    pub fn from_db(db: &PaymentDB) -> Self {
        Self {
            id: db.id.clone(),
            order_id: db.order_id.clone(),
            method: db.method.clone(),
            amount_cents: db.amount_cents.clone(),
            currency: db.currency.clone(),
            status: PaymentStatus::from_string(&db.status.clone()),
            created_at: db.created_at.clone(),
            updated_at: db.updated_at.clone(),
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct PaymentDB {
    pub id: String,
    pub order_id: String,
    pub method: String,
    pub amount_cents: i64,
    pub currency: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}