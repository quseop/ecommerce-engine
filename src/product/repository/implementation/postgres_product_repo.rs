use sqlx::PgPool;
use crate::product::structs::product::Product;
use crate::product::structs::product_new::ProductNew;
use actix_web::{web::Json, Result};
use actix_web::error::ErrorInternalServerError;
use async_trait::async_trait;
use crate::product::structs::dto::product_dto::ProductDTO;
use crate::product::structs::dto::product_image_dto::ProductImageDTO;
use crate::product::structs::dto::product_size_dto::ProductSizeDTO;
use futures::future::try_join_all;
use crate::product::repository::interface::repository::{ProductRepository};

#[derive(Clone)]
pub struct PostgresProductRepo {
    pub pg_pool: PgPool
}

#[async_trait]
impl ProductRepository for PostgresProductRepo {
    async fn add_product(&self, new_product: Json<ProductNew>) -> Result<Product> {
        let product:Product = Product::new(&new_product);
        let product_dto: ProductDTO = product.to_dto();
        let image_dto: Vec<ProductImageDTO> = product.to_image_dto();
        let size_dto: Vec<ProductSizeDTO> = product.to_size_dto();

        let category = product_dto.category.to_string();
        
        let product_dto: ProductDTO = sqlx::query_as(
            "INSERT INTO products(id, label, price_cents, description, category)
                VALUES ($1, $2, $3, $4, $5) RETURNING *")
            .bind(&product_dto.id)
            .bind(&product_dto.label)
            .bind(&product_dto.price_cents)
            .bind(&product_dto.description)
            .bind(category)
            .fetch_one(&self.pg_pool)
            .await
            .map_err(ErrorInternalServerError)?;

        let image_dto: Vec<ProductImageDTO> = try_join_all(
            image_dto.iter().map(|image| {
                sqlx::query_as(
                    "INSERT INTO product_images(id, product_id, image_url)
                     VALUES ($1, $2, $3)
                     RETURNING *",
                )
                .bind(&image.id)
                .bind(&image.product_id)
                .bind(&image.image_url)
                .fetch_one(&self.pg_pool)
            })
        )
        .await
        .map_err(ErrorInternalServerError)?;

        let size_dto = try_join_all(
            size_dto
                .iter()
                .map(|size|  {
                    sqlx::query_as("INSERT INTO product_sizes(id, product_id, size_value)
                                     VALUES ($1, $2, $3) RETURNING *")
                        .bind(&size.id)
                        .bind(&size.product_id)
                        .bind(&size.size_value)
                        .fetch_one(&self.pg_pool)
                })
        )
        .await
        .map_err(ErrorInternalServerError)?;

        Ok(Product::from_dto(&product_dto, &image_dto, &size_dto))
    }


}