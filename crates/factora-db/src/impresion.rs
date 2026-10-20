use factora_app::{ErrorRepositorio, RepositorioImpresion};
use factora_core::documento::TipoDocumento;
use rusqlite::OptionalExtension;

use crate::documentos::texto_enum;
use crate::{BaseDatos, error};

impl RepositorioImpresion for BaseDatos {
    fn plantilla(&self, tipo: TipoDocumento) -> Result<Option<String>, ErrorRepositorio> {
        self.conexion()
            .query_row("SELECT contenido FROM plantillas WHERE tipo = ?1", [texto_enum(&tipo)], |f| f.get(0))
            .optional()
            .map_err(error)
    }

    fn guardar_plantilla(&self, tipo: TipoDocumento, contenido: &str) -> Result<(), ErrorRepositorio> {
        self.conexion()
            .execute(
                "INSERT INTO plantillas (tipo, contenido) VALUES (?1, ?2)
                 ON CONFLICT (tipo) DO UPDATE SET contenido = excluded.contenido",
                [texto_enum(&tipo), contenido.to_string()],
            )
            .map(|_| ())
            .map_err(error)
    }

    fn borrar_plantilla(&self, tipo: TipoDocumento) -> Result<(), ErrorRepositorio> {
        self.conexion().execute("DELETE FROM plantillas WHERE tipo = ?1", [texto_enum(&tipo)]).map(|_| ()).map_err(error)
    }

    fn impresiones(&self, documento_id: i64) -> Result<u32, ErrorRepositorio> {
        self.conexion()
            .query_row("SELECT veces FROM impresiones WHERE documento_id = ?1", [documento_id], |f| f.get(0))
            .optional()
            .map(Option::unwrap_or_default)
            .map_err(error)
    }

    fn anotar_impresion(&self, documento_id: i64) -> Result<(), ErrorRepositorio> {
        self.conexion()
            .execute(
                "INSERT INTO impresiones (documento_id, veces) VALUES (?1, 1)
                 ON CONFLICT (documento_id) DO UPDATE SET veces = veces + 1",
                [documento_id],
            )
            .map(|_| ())
            .map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plantillas_y_contador() {
        let base = BaseDatos::en_memoria().unwrap();
        assert_eq!(base.plantilla(TipoDocumento::Factura).unwrap(), None);
        base.guardar_plantilla(TipoDocumento::Factura, "a").unwrap();
        base.guardar_plantilla(TipoDocumento::Factura, "b").unwrap();
        assert_eq!(base.plantilla(TipoDocumento::Factura).unwrap().as_deref(), Some("b"));
        base.borrar_plantilla(TipoDocumento::Factura).unwrap();
        assert_eq!(base.plantilla(TipoDocumento::Factura).unwrap(), None);

        base.conexion()
            .execute_batch(
                "INSERT INTO documentos (id, tipo, ejercicio, estado, fecha, condiciones, totales, base_imponible, total, pendiente)
                 VALUES (5, 'factura', 2026, 'emitido', '2026-01-01', '{}', '{}', '0', '0', '0')",
            )
            .unwrap();
        assert_eq!(base.impresiones(5).unwrap(), 0);
        base.anotar_impresion(5).unwrap();
        base.anotar_impresion(5).unwrap();
        assert_eq!(base.impresiones(5).unwrap(), 2);
    }
}
