use async_trait::async_trait;
use futures::future::try_join_all;
use sqlx::PgPool;
use crate::fulfillment::order::models::domain::order::{Order, OrderDB};
use crate::fulfillment::order::models::domain::order_item::OrderItem;
use crate::fulfillment::order::models::dto::order_new::OrderNew;
use crate::fulfillment::order::models::order_status::OrderStatus;
use crate::fulfillment::order::repository::interface::order_repo::OrderRepository;


pub struct PostgresOrderRepo {
    pub pool: PgPool
}


#[async_trait::async_trait]
impl OrderRepository for PostgresOrderRepo {
    async fn create_order(&self, new_order: OrderNew) -> actix_web::Result<Order> {
        let order = Order::new(&new_order);

        let order_db:OrderDB = sqlx::query_as(
            "INSERT INTO orders (id, user_id, status, subtotal_cents, tax_cents, total, notes, created_at, updated_at)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING *")
            .bind(&order.id)
            .bind(&order.user_id)
            .bind(&order.status.to_string())
            .bind(&order.subtotal_cents)
            .bind(&order.tax_cents)
            .bind(&order.total)
            .bind(&order.notes)
            .bind(&order.created_at)
            .bind(&order.updated_at)
            .fetch_one(&self.pool)
            .await
            .expect("Failed to insert");

        let items_from_db : Vec<OrderItem> = try_join_all(
            order.items.iter().map(|item| {
                sqlx::query_as(
                    "INSERT INTO order_item (id, order_id, product_id, quantity, price_cents, total_cents, created_at, updated_at)
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                     RETURNING *",
                )
                    .bind(&item.id)
                    .bind(&item.order_id)
                    .bind(&item.product_id)
                    .bind(&item.quantity)
                    .bind(&item.price_cents)
                    .bind(&item.total_cents)
                    .bind(&item.created_at)
                    .bind(&item.updated_at)
                    .fetch_one(&self.pool)
            })
        )
            .await
            .expect("Failed to insert items");
        
        let order = Order {
            id: order_db.id,
            user_id: order_db.user_id,
            status: OrderStatus::from_string(&order_db.status),
            items: items_from_db,
            subtotal_cents: order_db.subtotal_cents,
            tax_cents: order_db.tax_cents,
            total: order_db.total,
            notes: order_db.notes,
            created_at: order_db.created_at,
            updated_at: order_db.updated_at
        };

        Ok(order)
    }
}

impl PostgresOrderRepo {
    pub fn new(pool: PgPool) -> Self {
        Self {
            pool
        }
    }
}