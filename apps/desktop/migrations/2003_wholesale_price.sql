-- 2003: add wholesale_price_minor column
-- New wholesale price per product; NULL means charge shelf price.
-- Backfill from the deepest existing price_break rung so old databases
-- get the wholesale price immediately without a manual edit.
ALTER TABLE products ADD COLUMN wholesale_price_minor INTEGER
  CHECK (wholesale_price_minor IS NULL OR wholesale_price_minor >= 0);
UPDATE products
SET wholesale_price_minor = (
  SELECT price_minor FROM price_breaks
  WHERE price_breaks.product_id = products.id
  ORDER BY min_qty DESC LIMIT 1
);
