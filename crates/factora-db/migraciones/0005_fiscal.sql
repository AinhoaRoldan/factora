-- Contabilidad fiscal: bienes de inversión y liquidaciones guardadas (303 y 130).
-- Importes y porcentajes como TEXT decimal; fechas AAAA-MM-DD.
CREATE TABLE bienes_inversion (
    id                 INTEGER PRIMARY KEY,
    descripcion        TEXT    NOT NULL,
    fecha_adquisicion  TEXT    NOT NULL,
    fecha_inicio_uso   TEXT,
    valor_adquisicion  TEXT    NOT NULL,
    iva                TEXT    NOT NULL DEFAULT '0',
    porcentaje_anual   TEXT    NOT NULL,
    anios              INTEGER,
    proveedor          TEXT    NOT NULL DEFAULT '',
    referencia_factura TEXT    NOT NULL DEFAULT '',
    gasto_id           INTEGER REFERENCES documentos (id) ON DELETE SET NULL,
    fecha_baja         TEXT,
    importe_venta      TEXT    NOT NULL DEFAULT '0',
    motivo_baja        TEXT    NOT NULL DEFAULT '',
    notas              TEXT    NOT NULL DEFAULT ''
);
CREATE UNIQUE INDEX bienes_inversion_gasto ON bienes_inversion (gasto_id) WHERE gasto_id IS NOT NULL;

-- Resultado de cada autoliquidación guardada: arrastra las cuotas a compensar del 303 y los
-- pagos fraccionados anteriores del 130.
CREATE TABLE liquidaciones (
    modelo      TEXT    NOT NULL,             -- '303' | '130'
    ejercicio   INTEGER NOT NULL,
    periodo     TEXT    NOT NULL,             -- '1T'..'4T'
    resultado   TEXT    NOT NULL,
    a_compensar TEXT    NOT NULL DEFAULT '0',
    fecha       TEXT    NOT NULL,
    PRIMARY KEY (modelo, ejercicio, periodo)
);
