DROP TABLE IF EXISTS payments;
DROP TABLE IF EXISTS shipping;
DROP TABLE IF EXISTS order_item;
DROP TABLE IF EXISTS orders;

-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS orders (
    id             VARCHAR(255)     PRIMARY KEY,
    user_id        VARCHAR(255)     NOT NULL,
    status         VARCHAR(40)      NOT NULL,
    subtotal_cents BIGINT           NOT NULL,
    tax_cents      BIGINT           NOT NULL,
    total          BIGINT           NOT NULL,
    notes          TEXT             NOT NULL,
    created_at     VARCHAR(255)     NOT NULL,
    updated_at     VARCHAR(255)     NOT NULL
);
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS order_item (
    id             VARCHAR(255) PRIMARY KEY,
    order_id       VARCHAR(255) NOT NULL,
    product_id     VARCHAR(255) NOT NULL,
    quantity       INT          NOT NULL,
    price_cents    BIGINT       NOT NULL,
    total_cents    BIGINT       NOT NULL,
    created_at     VARCHAR(255) NOT NULL,
    updated_at     VARCHAR(255) NOT NULL
);
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS shipping (
    id              VARCHAR(255) PRIMARY KEY,
    order_id        VARCHAR(255) NOT NULL,
    cost_cents      BIGINT       NOT NULL,
    status          VARCHAR(40)  NOT NULL,
    address         TEXT NOT NULL,
    tracking_number VARCHAR(255) NOT NULL,
    created_at      VARCHAR(255) NOT NULL
);

-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS payments
(
    id           VARCHAR(255) PRIMARY KEY,
    order_id     VARCHAR(255) NOT NULL,
    method       VARCHAR(40)  NOT NULL,
    amount_cents BIGINT       NOT NULL,
    currency     VARCHAR(3)   NOT NULL,
    status       VARCHAR(40)  NOT NULL,
    created_at   VARCHAR(255) NOT NULL,
    updated_at   VARCHAR(255) NOT NULL
);
