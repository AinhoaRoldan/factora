-- Correo electrónico: configuración (una fila, JSON), plantillas por tipo de documento y bandeja.
CREATE TABLE configuracion_correo (
    id    INTEGER PRIMARY KEY CHECK (id = 1),
    datos TEXT NOT NULL
);

CREATE TABLE plantillas_correo (
    tipo   TEXT PRIMARY KEY,
    asunto TEXT NOT NULL,
    cuerpo TEXT NOT NULL
);

CREATE TABLE mensajes (
    id           INTEGER PRIMARY KEY,
    para         TEXT    NOT NULL,          -- JSON
    cc           TEXT    NOT NULL,          -- JSON
    asunto       TEXT    NOT NULL,
    cuerpo       TEXT    NOT NULL,
    estado       TEXT    NOT NULL,
    error        TEXT    NOT NULL DEFAULT '',
    documento_id INTEGER,
    creado       TEXT    NOT NULL,
    enviado      TEXT
);

CREATE TABLE adjuntos (
    mensaje_id INTEGER NOT NULL REFERENCES mensajes (id) ON DELETE CASCADE,
    orden      INTEGER NOT NULL,
    nombre     TEXT    NOT NULL,
    tipo_mime  TEXT    NOT NULL,
    contenido  BLOB    NOT NULL,
    PRIMARY KEY (mensaje_id, orden)
);
