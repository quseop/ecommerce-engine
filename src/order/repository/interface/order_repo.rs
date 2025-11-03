pub trait  OrderRepository {
    async fn create_order() -> Result<(), String>;
}