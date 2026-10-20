-- Tallas y colores y trazabilidad. Las columnas nuevas de las líneas toman valores vacíos, así
-- que las existencias de los artículos (iniciales + movimientos de las líneas) no cambian.
ALTER TABLE lineas ADD COLUMN talla TEXT NOT NULL DEFAULT '';
ALTER TABLE lineas ADD COLUMN color TEXT NOT NULL DEFAULT '';
ALTER TABLE lineas ADD COLUMN lote TEXT NOT NULL DEFAULT '';
ALTER TABLE lineas ADD COLUMN caducidad TEXT;
CREATE INDEX lineas_lote ON lineas (articulo_id, lote) WHERE lote <> '';

-- Configuración de tallas, colores, patrones de códigos de barras y activación (JSON).
CREATE TABLE configuracion_variantes (
    id    INTEGER PRIMARY KEY CHECK (id = 1),
    datos TEXT    NOT NULL
);

-- Tallas y colores en uso de cada artículo y existencias por combinación (JSON).
CREATE TABLE variantes_articulos (
    articulo_id INTEGER PRIMARY KEY REFERENCES articulos (id) ON DELETE CASCADE,
    datos       TEXT    NOT NULL
);

-- Artículos que llevan trazabilidad.
CREATE TABLE trazabilidad_articulos (
    articulo_id INTEGER PRIMARY KEY REFERENCES articulos (id) ON DELETE CASCADE
);

-- Lotes dados de alta a mano (los demás salen de las líneas de los documentos).
CREATE TABLE lotes (
    articulo_id           INTEGER NOT NULL REFERENCES articulos (id) ON DELETE CASCADE,
    lote                  TEXT    NOT NULL,
    caducidad             TEXT,
    existencias_iniciales TEXT    NOT NULL DEFAULT '0',
    PRIMARY KEY (articulo_id, lote)
);
