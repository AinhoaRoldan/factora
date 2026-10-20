-- Plantillas de impresión personalizadas por tipo de documento y veces que se ha impreso cada documento.
CREATE TABLE plantillas (
    tipo      TEXT PRIMARY KEY,
    contenido TEXT NOT NULL
);

CREATE TABLE impresiones (
    documento_id INTEGER PRIMARY KEY REFERENCES documentos (id) ON DELETE CASCADE,
    veces        INTEGER NOT NULL DEFAULT 0
);
