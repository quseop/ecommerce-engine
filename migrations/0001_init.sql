DROP TABLE IF EXISTS product_sizes;
DROP TABLE IF EXISTS product_images;
DROP TABLE IF EXISTS products;


CREATE TABLE IF NOT EXISTS products (
    id VARCHAR PRIMARY KEY,
    label VARCHAR(255) NOT NULL,
    price_cents BIGINT NOT NULL,
    description TEXT NOT NULL,
    category VARCHAR(50) NOT NULL
);

CREATE TABLE IF NOT EXISTS product_sizes (
    id VARCHAR PRIMARY KEY,
    product_id VARCHAR NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    size_value VARCHAR(20) NOT NULL
);

CREATE TABLE IF NOT EXISTS product_images (
    id VARCHAR PRIMARY KEY,
    product_id VARCHAR NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    image_url VARCHAR(255) NOT NULL UNIQUE
);