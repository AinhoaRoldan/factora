-- El listado de documentos pregunta, por cada fila, si alguna rectificativa la rectifica
-- (EXISTS ... WHERE rectifica = d.id): sin índice era un recorrido de toda la tabla por cada fila,
-- es decir, un coste cuadrático. Con 4.000 facturas tardaba 30 s en SQLite; con el índice, 0,2 s.
CREATE INDEX documentos_rectifica ON documentos (rectifica);
