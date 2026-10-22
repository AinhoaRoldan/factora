-- Envío de los registros de facturación a la AEAT.
-- Los datos que no entran en la huella (desglose, destinatarios…) se guardan con el registro al
-- emitir la factura: se remite lo registrado entonces. Los registros anteriores (NULL) no los tienen.
ALTER TABLE registros_facturacion ADD COLUMN datos_envio TEXT;

-- Cada envío a la AEAT (de 1 a 1.000 registros). Se guarda también el que no obtiene respuesta.
CREATE TABLE envios_aeat (
    id            INTEGER PRIMARY KEY,
    entorno       TEXT    NOT NULL,
    fecha_hora    TEXT    NOT NULL,
    registros     INTEGER NOT NULL,
    estado        TEXT,
    csv           TEXT,
    tiempo_espera INTEGER NOT NULL,
    error         TEXT
);

-- Lo último que dijo la AEAT de cada registro, por entorno: sin fila = pendiente de enviar.
CREATE TABLE situacion_registros_aeat (
    registro_id       INTEGER NOT NULL REFERENCES registros_facturacion (id),
    entorno           TEXT    NOT NULL,
    envio_id          INTEGER NOT NULL REFERENCES envios_aeat (id),
    estado            TEXT    NOT NULL,
    codigo_error      INTEGER,
    descripcion_error TEXT,
    PRIMARY KEY (registro_id, entorno)
);
