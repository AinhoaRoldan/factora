-- Domiciliación SEPA: cuenta y mandato de cada cliente, identificador de acreedor de la empresa
-- y remesas generadas (para poder deshacerlas).
ALTER TABLE clientes ADD COLUMN iban TEXT NOT NULL DEFAULT '';
ALTER TABLE clientes ADD COLUMN bic TEXT NOT NULL DEFAULT '';
ALTER TABLE clientes ADD COLUMN mandato_referencia TEXT NOT NULL DEFAULT '';
ALTER TABLE clientes ADD COLUMN mandato_fecha TEXT;

ALTER TABLE empresa ADD COLUMN identificador_sepa TEXT NOT NULL DEFAULT '';

CREATE TABLE remesas (
    id            INTEGER PRIMARY KEY,
    identificador TEXT    NOT NULL UNIQUE,
    fecha         TEXT    NOT NULL,
    recibos       TEXT    NOT NULL, -- JSON: recibos incluidos (documento, plazo, cliente, importe…)
    total         TEXT    NOT NULL,
    xml           TEXT    NOT NULL,
    deshecha      INTEGER NOT NULL DEFAULT 0
);
