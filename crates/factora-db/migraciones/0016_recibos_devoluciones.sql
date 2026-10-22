-- Recibos manuales (cobros que no salen de ningún documento), apunte bancario del abono de cada
-- remesa y devoluciones o rechazos de recibos remesados.
ALTER TABLE remesas ADD COLUMN cuenta_id INTEGER;
ALTER TABLE remesas ADD COLUMN apunte_id INTEGER;

CREATE TABLE recibos_manuales (
    id                 INTEGER PRIMARY KEY,
    cliente_id         INTEGER NOT NULL,
    fecha              TEXT,
    vencimiento        TEXT,
    importe            TEXT    NOT NULL,
    concepto           TEXT    NOT NULL,
    iban               TEXT    NOT NULL DEFAULT '',
    bic                TEXT    NOT NULL DEFAULT '',
    mandato_referencia TEXT    NOT NULL DEFAULT '',
    mandato_fecha      TEXT,
    cobrado            INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE devoluciones (
    id        INTEGER PRIMARY KEY,
    remesa_id INTEGER NOT NULL REFERENCES remesas (id),
    numero    TEXT    NOT NULL, -- número del recibo («2600007-1», «RM00003»)
    recibo    TEXT    NOT NULL, -- JSON: el recibo tal como se remesó
    fecha     TEXT    NOT NULL,
    motivo    TEXT    NOT NULL, -- código SEPA (AT-R3)
    clase     TEXT    NOT NULL, -- rechazo | devolucion
    fichero   TEXT    NOT NULL DEFAULT '',
    apunte_id INTEGER,
    UNIQUE (remesa_id, numero)
);
