-- Datos de la empresa: una sola fila por base de datos.
CREATE TABLE empresa (
    id                   INTEGER PRIMARY KEY CHECK (id = 1),
    codigo               TEXT    NOT NULL,
    nombre               TEXT    NOT NULL,
    nombre_fiscal        TEXT    NOT NULL DEFAULT '',
    nif                  TEXT    NOT NULL,
    direccion            TEXT    NOT NULL DEFAULT '',
    codigo_postal        TEXT    NOT NULL DEFAULT '',
    poblacion            TEXT    NOT NULL DEFAULT '',
    provincia            TEXT    NOT NULL DEFAULT '',
    telefono             TEXT    NOT NULL DEFAULT '',
    email                TEXT    NOT NULL DEFAULT '',
    web                  TEXT    NOT NULL DEFAULT '',
    iban                 TEXT    NOT NULL DEFAULT '',
    bic                  TEXT    NOT NULL DEFAULT '',
    recargo_equivalencia INTEGER NOT NULL DEFAULT 0,
    retencion            TEXT    NOT NULL DEFAULT '15',
    tipos_iva            TEXT    NOT NULL DEFAULT '["21","10","4","0"]', -- JSON
    ejercicio            INTEGER NOT NULL,
    epigrafes_gasto      TEXT    NOT NULL DEFAULT '[]'                   -- JSON
);
