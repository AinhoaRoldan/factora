-- Registros de facturación Veri*factu: cadena de solo adición (los disparadores impiden alterarla).
CREATE TABLE registros_facturacion (
    id               INTEGER PRIMARY KEY,
    documento_id     INTEGER NOT NULL,
    tipo             TEXT    NOT NULL,
    nif_emisor       TEXT    NOT NULL,
    num_serie        TEXT    NOT NULL,
    fecha_expedicion TEXT    NOT NULL,
    tipo_factura     TEXT,
    cuota_total      TEXT    NOT NULL,
    importe_total    TEXT    NOT NULL,
    huella_anterior  TEXT    NOT NULL,
    huella           TEXT    NOT NULL,
    fecha_hora       TEXT    NOT NULL
);
CREATE INDEX registros_documento ON registros_facturacion (documento_id);

CREATE TRIGGER registros_facturacion_inmutables_u BEFORE UPDATE ON registros_facturacion
BEGIN
    SELECT RAISE(ABORT, 'los registros de facturación no se pueden modificar');
END;

CREATE TRIGGER registros_facturacion_inmutables_d BEFORE DELETE ON registros_facturacion
BEGIN
    SELECT RAISE(ABORT, 'los registros de facturación no se pueden borrar');
END;
