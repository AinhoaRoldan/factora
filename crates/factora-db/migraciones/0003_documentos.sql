-- Documentos de venta y compra (presupuestos, albaranes, facturas, tiques, gastos, pedidos a proveedor).
-- Importes y porcentajes como TEXT decimal; las estructuras auxiliares como JSON.
CREATE TABLE documentos (
    id                 INTEGER PRIMARY KEY,
    tipo               TEXT    NOT NULL,
    serie              TEXT    NOT NULL DEFAULT '',
    ejercicio          INTEGER NOT NULL,
    numero             INTEGER,
    estado             TEXT    NOT NULL,
    fecha              TEXT    NOT NULL,
    fecha_operacion    TEXT,
    tercero_id         INTEGER,
    tercero_nombre     TEXT    NOT NULL DEFAULT '',
    tercero_nif        TEXT    NOT NULL DEFAULT '',
    tercero_direccion  TEXT    NOT NULL DEFAULT '',
    tercero_cp         TEXT    NOT NULL DEFAULT '',
    tercero_poblacion  TEXT    NOT NULL DEFAULT '',
    tercero_provincia  TEXT    NOT NULL DEFAULT '',
    tercero_pais       TEXT    NOT NULL DEFAULT 'ES',
    condiciones        TEXT    NOT NULL,          -- JSON
    forma_pago         TEXT,                      -- JSON
    agente_id          INTEGER,
    comision           TEXT    NOT NULL DEFAULT '0',
    notas              TEXT    NOT NULL DEFAULT '',
    referencia_externa TEXT    NOT NULL DEFAULT '',
    epigrafe           INTEGER,
    deducible          INTEGER NOT NULL DEFAULT 1,
    recibido           INTEGER NOT NULL DEFAULT 0,
    totales            TEXT    NOT NULL,          -- JSON (desglose por tipo de IVA)
    base_imponible     TEXT    NOT NULL,
    total              TEXT    NOT NULL,
    pendiente          TEXT    NOT NULL,
    signo_stock        INTEGER NOT NULL DEFAULT 0,
    destino            INTEGER REFERENCES documentos (id) ON DELETE SET NULL,
    rectifica          INTEGER REFERENCES documentos (id),
    motivo             TEXT    NOT NULL DEFAULT '',
    UNIQUE (tipo, serie, ejercicio, numero)
);
CREATE INDEX documentos_tipo_fecha ON documentos (tipo, fecha);
CREATE INDEX documentos_tercero ON documentos (tercero_id);

CREATE TABLE lineas (
    documento_id INTEGER NOT NULL REFERENCES documentos (id) ON DELETE CASCADE,
    orden        INTEGER NOT NULL,
    articulo_id  INTEGER,
    codigo       TEXT    NOT NULL DEFAULT '',
    descripcion  TEXT    NOT NULL DEFAULT '',
    cantidad     TEXT    NOT NULL,
    precio       TEXT    NOT NULL,
    descuento    TEXT    NOT NULL,
    iva          TEXT    NOT NULL,
    comentario   INTEGER NOT NULL DEFAULT 0,
    mueve_stock  INTEGER NOT NULL DEFAULT 1,
    PRIMARY KEY (documento_id, orden)
);
CREATE INDEX lineas_articulo ON lineas (articulo_id);

CREATE TABLE plazos (
    documento_id INTEGER NOT NULL REFERENCES documentos (id) ON DELETE CASCADE,
    numero       INTEGER NOT NULL,
    vencimiento  TEXT    NOT NULL,
    importe      TEXT    NOT NULL,
    pagado       INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (documento_id, numero)
);
CREATE INDEX plazos_vencimiento ON plazos (vencimiento);

CREATE TABLE documento_origenes (
    destino_id INTEGER NOT NULL REFERENCES documentos (id) ON DELETE CASCADE,
    origen_id  INTEGER NOT NULL REFERENCES documentos (id),
    PRIMARY KEY (destino_id, origen_id)
);
