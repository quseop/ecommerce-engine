use crate::payment::structs::dto::payment_new::PaymentNew;

pub struct Payment {
    pub id: String,
    pub order_id: String,
    pub method: String,
    pub amount_cents: i64,
    pub currency: String,
    pub status: String,
    pub transaction_id: String,
    pub created_at: String,
    pub updated_at: String,
}

impl Payment {
    pub fn new(new_payment: &PaymentNew) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            order_id: uuid::Uuid::new_v4().to_string(), // todo: change to order_id from OrderNew
            method: new_payment.method.clone(),
            amount_cents: new_payment.amount_cents.clone(),
            currency: new_payment.currency.clone(),
            status: new_payment.status.clone(),
            transaction_id: uuid::Uuid::new_v4().to_string(),
            created_at: new_payment.created_at.clone(),
            updated_at: new_payment.updated_at.clone(),
        }
    }
}