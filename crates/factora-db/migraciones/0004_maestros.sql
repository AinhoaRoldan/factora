-- Maestros: proveedores, agentes, artículos, formas de pago y listas (familias, rutas).
-- Importes y porcentajes como TEXT decimal. Las existencias de los artículos no se guardan: son
-- las iniciales más los movimientos de las líneas de documentos (lineas.mueve_stock × documentos.signo_stock).

CREATE TABLE proveedores (
    id            INTEGER PRIMARY KEY,
    codigo        TEXT    NOT NULL UNIQUE,
    nombre        TEXT    NOT NULL,
    nombre_fiscal TEXT    NOT NULL DEFAULT '',
    nif           TEXT    NOT NULL DEFAULT '',
    pais          TEXT    NOT NULL DEFAULT 'ES',
    direccion     TEXT    NOT NULL DEFAULT '',
    codigo_postal TEXT    NOT NULL DEFAULT '',
    poblacion     TEXT    NOT NULL DEFAULT '',
    provincia     TEXT    NOT NULL DEFAULT '',
    telefono      TEXT    NOT NULL DEFAULT '',
    email         TEXT    NOT NULL DEFAULT '',
    web           TEXT    NOT NULL DEFAULT '',
    contacto      TEXT    NOT NULL DEFAULT '',
    iban          TEXT    NOT NULL DEFAULT '',
    bic           TEXT    NOT NULL DEFAULT '',
    epigrafe      INTEGER,
    retencion     TEXT    NOT NULL DEFAULT '0',
    exento_iva    INTEGER NOT NULL DEFAULT 0,
    notas         TEXT    NOT NULL DEFAULT ''
);
CREATE INDEX proveedores_nombre ON proveedores (nombre);
CREATE INDEX proveedores_nif ON proveedores (nif);

CREATE TABLE agentes (
    id       INTEGER PRIMARY KEY,
    codigo   TEXT NOT NULL UNIQUE,
    nombre   TEXT NOT NULL,
    comision TEXT NOT NULL DEFAULT '0',
    rutas    TEXT NOT NULL DEFAULT '[]', -- JSON
    notas    TEXT NOT NULL DEFAULT ''
);

-- AUTOINCREMENT: un id borrado no se reutiliza, porque las líneas de documentos lo conservan.
CREATE TABLE articulos (
    id                    INTEGER PRIMARY KEY AUTOINCREMENT,
    codigo                TEXT    NOT NULL UNIQUE,
    descripcion           TEXT    NOT NULL,
    familia               TEXT    NOT NULL DEFAULT '',
    proveedor_id          INTEGER REFERENCES proveedores (id) ON DELETE SET NULL,
    referencia_proveedor  TEXT    NOT NULL DEFAULT '',
    precio_compra         TEXT    NOT NULL DEFAULT '0',
    tarifas               TEXT    NOT NULL,          -- JSON: [{margen, precio}] × 3
    iva                   TEXT    NOT NULL,
    iva_incluido          INTEGER NOT NULL DEFAULT 0,
    descuento             TEXT    NOT NULL DEFAULT '0',
    sin_descuento         INTEGER NOT NULL DEFAULT 0,
    comision              TEXT    NOT NULL DEFAULT '0',
    existencias_iniciales TEXT    NOT NULL DEFAULT '0',
    existencias_minimas   TEXT    NOT NULL DEFAULT '0',
    codigo_barras         TEXT    NOT NULL DEFAULT '',
    notas                 TEXT    NOT NULL DEFAULT ''
);
CREATE INDEX articulos_familia ON articulos (familia);
CREATE INDEX articulos_proveedor ON articulos (proveedor_id);
CREATE INDEX articulos_codigo_barras ON articulos (codigo_barras);

-- Datos comerciales de los clientes.
ALTER TABLE clientes ADD COLUMN agente_id INTEGER REFERENCES agentes (id) ON DELETE SET NULL;
ALTER TABLE clientes ADD COLUMN comision TEXT NOT NULL DEFAULT '0';
ALTER TABLE clientes ADD COLUMN ruta TEXT NOT NULL DEFAULT '';
CREATE INDEX clientes_ruta ON clientes (ruta);

CREATE TABLE formas_pago (
    id           INTEGER PRIMARY KEY,
    nombre       TEXT NOT NULL UNIQUE COLLATE NOCASE,
    vencimientos TEXT NOT NULL -- JSON: [{"unidad": "dias" | "meses", "cantidad": n}]
);
-- Las mismas que FactuCont crea en cada empresa (`listas::formas_pago_por_defecto`).
INSERT INTO formas_pago (nombre, vencimientos) VALUES
    ('Contado', '[{"unidad":"dias","cantidad":0}]'),
    ('30 días', '[{"unidad":"meses","cantidad":1}]'),
    ('60 días', '[{"unidad":"meses","cantidad":2}]'),
    ('90 días', '[{"unidad":"meses","cantidad":3}]'),
    ('30/60 días', '[{"unidad":"meses","cantidad":1},{"unidad":"meses","cantidad":2}]'),
    ('30/60/90 días', '[{"unidad":"meses","cantidad":1},{"unidad":"meses","cantidad":2},{"unidad":"meses","cantidad":3}]'),
    ('4 meses', '[{"unidad":"meses","cantidad":1},{"unidad":"meses","cantidad":2},{"unidad":"meses","cantidad":3},{"unidad":"meses","cantidad":4}]'),
    ('5 meses', '[{"unidad":"meses","cantidad":1},{"unidad":"meses","cantidad":2},{"unidad":"meses","cantidad":3},{"unidad":"meses","cantidad":4},{"unidad":"meses","cantidad":5}]'),
    ('6 meses', '[{"unidad":"meses","cantidad":1},{"unidad":"meses","cantidad":2},{"unidad":"meses","cantidad":3},{"unidad":"meses","cantidad":4},{"unidad":"meses","cantidad":5},{"unidad":"meses","cantidad":6}]');

-- Listas de sugerencias de la empresa (familias, rutas).
CREATE TABLE listas (
    lista TEXT    NOT NULL,
    orden INTEGER NOT NULL,
    valor TEXT    NOT NULL,
    PRIMARY KEY (lista, orden)
);
