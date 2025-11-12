#[derive(Clone, serde::Deserialize, serde::Serialize)]
pub struct Address {
    pub id: String,
    pub shipping_id: String,
    pub recipient_name: String,
    pub line1: String,
    pub line2: String,
    pub city: String,
    pub province: String,
    pub postal_code: String,
    pub country: String,
    pub phone: String,
}

#[derive(Clone, serde::Deserialize, serde::Serialize)]
pub struct AddressNew {
    pub recipient_name: String,
    pub line1: String,
    pub line2: String,
    pub city: String,
    pub province: String,
    pub postal_code: String,
    pub country: String,
    pub phone: String,
}