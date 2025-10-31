DROP TABLE IF EXISTS cart_items;
DROP TABLE IF EXISTS carts;

DROP TABLE IF EXISTS product_sizes;
DROP TABLE IF EXISTS product_images;
DROP TABLE IF EXISTS products;



-- ---------------------------------------------------------------------------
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

-- ---------------------------------------------------------------------------

CREATE TABLE IF NOT EXISTS carts (
    id VARCHAR PRIMARY KEY,
    user_id VARCHAR NOT NULL, -- REFERENCES users(id) ON DELETE CASCADE
    quantity INT NOT NULL,
    total_amount_cents BIGINT NOT NULL
);

CREATE TABLE IF NOT EXISTS cart_items (
    id VARCHAR PRIMARY KEY,
    cart_id VARCHAR NOT NULL REFERENCES carts(id) ON DELETE CASCADE,
    product_id VARCHAR NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    unit_price_cents BIGINT NOT NULL,
    quantity INT NOT NULL,
    total_cents BIGINT NOT NULL
)