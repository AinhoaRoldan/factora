CREATE TABLE clientes (
    id                   INTEGER PRIMARY KEY,
    codigo               TEXT    NOT NULL UNIQUE,
    nombre               TEXT    NOT NULL,
    nombre_fiscal        TEXT    NOT NULL DEFAULT '',
    nif                  TEXT    NOT NULL DEFAULT '',
    pais                 TEXT    NOT NULL DEFAULT 'ES',
    direccion            TEXT    NOT NULL DEFAULT '',
    codigo_postal        TEXT    NOT NULL DEFAULT '',
    poblacion            TEXT    NOT NULL DEFAULT '',
    provincia            TEXT    NOT NULL DEFAULT '',
    telefono             TEXT    NOT NULL DEFAULT '',
    email                TEXT    NOT NULL DEFAULT '',
    tarifa               INTEGER NOT NULL DEFAULT 1 CHECK (tarifa BETWEEN 1 AND 3),
    recargo_equivalencia INTEGER NOT NULL DEFAULT 0,
    retiene              INTEGER NOT NULL DEFAULT 0,
    exento_iva           INTEGER NOT NULL DEFAULT 0,
    notas                TEXT    NOT NULL DEFAULT ''
);

CREATE INDEX clientes_nombre ON clientes (nombre);
CREATE INDEX clientes_nif ON clientes (nif);
