-- Bancos (cuentas y apuntes), configuración de funcionamiento y ejercicios archivados.

CREATE TABLE cuentas_bancarias (
    id                  INTEGER PRIMARY KEY,
    nombre              TEXT    NOT NULL UNIQUE COLLATE NOCASE,
    iban                TEXT    NOT NULL DEFAULT '',
    bic                 TEXT    NOT NULL DEFAULT '',
    saldo_inicial       TEXT    NOT NULL DEFAULT '0',
    fecha_saldo_inicial TEXT,
    activa              INTEGER NOT NULL DEFAULT 1,
    notas               TEXT    NOT NULL DEFAULT ''
);

-- El id crece con el orden de introducción y desempata los apuntes del mismo día.
CREATE TABLE apuntes (
    id           INTEGER PRIMARY KEY,
    cuenta_id    INTEGER NOT NULL REFERENCES cuentas_bancarias (id) ON DELETE CASCADE,
    fecha        TEXT    NOT NULL,
    concepto     TEXT    NOT NULL,
    importe      TEXT    NOT NULL,
    documento_id INTEGER REFERENCES documentos (id) ON DELETE SET NULL,
    notas        TEXT    NOT NULL DEFAULT ''
);
CREATE INDEX apuntes_cuenta_fecha ON apuntes (cuenta_id, fecha, id);
CREATE INDEX apuntes_documento ON apuntes (documento_id);

-- Configuración de funcionamiento de la empresa: una fila con un JSON (las opciones nuevas
-- toman su valor por omisión al leer).
CREATE TABLE configuracion (
    id    INTEGER PRIMARY KEY CHECK (id = 1),
    datos TEXT    NOT NULL
);

CREATE TABLE ejercicios_cerrados (
    ejercicio INTEGER PRIMARY KEY,
    fecha     TEXT    NOT NULL,
    copia     TEXT    NOT NULL DEFAULT ''
);
