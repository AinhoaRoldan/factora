use chrono::NaiveDate;
use factora_app::{ErrorRepositorio, RepositorioBienes, RepositorioFiscal};
use factora_core::fiscal::bienes::{Bien, DatosBien};
use factora_core::fiscal::liquidacion::{Liquidacion, ModeloLiquidacion};
use factora_core::fiscal::periodo::{Periodo, PeriodoFiscal};
use rusqlite::{OptionalExtension, Row, named_params, params};

use crate::{BaseDatos, conversion, decimal, error};

fn fecha(fila: &Row<'_>, columna: &str) -> rusqlite::Result<NaiveDate> {
    let texto: String = fila.get(columna)?;
    texto.parse().map_err(|e| conversion(columna, e))
}

fn fecha_opcional(fila: &Row<'_>, columna: &str) -> rusqlite::Result<Option<NaiveDate>> {
    let texto: Option<String> = fila.get(columna)?;
    texto.map(|t| t.parse().map_err(|e| conversion(columna, e))).transpose()
}

fn bien(fila: &Row<'_>) -> rusqlite::Result<Bien> {
    Ok(Bien {
        id: fila.get("id")?,
        datos: DatosBien {
            descripcion: fila.get("descripcion")?,
            fecha_adquisicion: fecha(fila, "fecha_adquisicion")?,
            fecha_inicio_uso: fecha_opcional(fila, "fecha_inicio_uso")?,
            valor_adquisicion: decimal(fila, "valor_adquisicion")?,
            iva: decimal(fila, "iva")?,
            porcentaje_anual: decimal(fila, "porcentaje_anual")?,
            anios: fila.get("anios")?,
            proveedor: fila.get("proveedor")?,
            referencia_factura: fila.get("referencia_factura")?,
            gasto_id: fila.get("gasto_id")?,
            fecha_baja: fecha_opcional(fila, "fecha_baja")?,
            importe_venta: decimal(fila, "importe_venta")?,
            motivo_baja: fila.get("motivo_baja")?,
            notas: fila.get("notas")?,
        },
    })
}

const COLUMNAS_BIEN: &str = "descripcion, fecha_adquisicion, fecha_inicio_uso, valor_adquisicion, iva, porcentaje_anual,
    anios, proveedor, referencia_factura, gasto_id, fecha_baja, importe_venta, motivo_baja, notas";

fn guardar_bien(base: &BaseDatos, id: Option<i64>, d: &DatosBien) -> Result<i64, ErrorRepositorio> {
    let conexion = base.conexion();
    let parametros = named_params! {
        ":descripcion": d.descripcion, ":fecha_adquisicion": d.fecha_adquisicion.to_string(),
        ":fecha_inicio_uso": d.fecha_inicio_uso.map(|f| f.to_string()),
        ":valor_adquisicion": d.valor_adquisicion.to_string(), ":iva": d.iva.to_string(),
        ":porcentaje_anual": d.porcentaje_anual.to_string(), ":anios": d.anios, ":proveedor": d.proveedor,
        ":referencia_factura": d.referencia_factura, ":gasto_id": d.gasto_id,
        ":fecha_baja": d.fecha_baja.map(|f| f.to_string()), ":importe_venta": d.importe_venta.to_string(),
        ":motivo_baja": d.motivo_baja, ":notas": d.notas,
    };
    let nombres: Vec<&str> = COLUMNAS_BIEN.split(',').map(str::trim).collect();
    match id {
        None => {
            let valores = nombres.iter().map(|c| format!(":{c}")).collect::<Vec<_>>().join(", ");
            conexion
                .execute(&format!("INSERT INTO bienes_inversion ({COLUMNAS_BIEN}) VALUES ({valores})"), parametros)
                .map_err(error)?;
            Ok(conexion.last_insert_rowid())
        }
        Some(id) => {
            let asignaciones = nombres.iter().map(|c| format!("{c} = :{c}")).collect::<Vec<_>>().join(", ");
            let mut con_id = parametros.to_vec();
            con_id.push((":id", &id));
            conexion
                .execute(&format!("UPDATE bienes_inversion SET {asignaciones} WHERE id = :id"), con_id.as_slice())
                .map_err(error)?;
            Ok(id)
        }
    }
}

impl RepositorioBienes for BaseDatos {
    fn listar_bienes(&self) -> Result<Vec<Bien>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion
            .prepare_cached("SELECT * FROM bienes_inversion ORDER BY COALESCE(fecha_inicio_uso, fecha_adquisicion), id")
            .map_err(error)?;
        let filas = consulta.query_map([], bien).map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)
    }

    fn obtener_bien(&self, id: i64) -> Result<Option<Bien>, ErrorRepositorio> {
        self.conexion().query_row("SELECT * FROM bienes_inversion WHERE id = ?1", [id], bien).optional().map_err(error)
    }

    fn insertar_bien(&self, datos: &DatosBien) -> Result<Bien, ErrorRepositorio> {
        Ok(Bien { id: guardar_bien(self, None, datos)?, datos: datos.clone() })
    }

    fn actualizar_bien(&self, bien: &Bien) -> Result<(), ErrorRepositorio> {
        guardar_bien(self, Some(bien.id), &bien.datos).map(|_| ())
    }

    fn borrar_bien(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        self.conexion().execute("DELETE FROM bienes_inversion WHERE id = ?1", [id]).map(|n| n > 0).map_err(error)
    }
}

fn liquidacion(fila: &Row<'_>) -> rusqlite::Result<Liquidacion> {
    let modelo: String = fila.get("modelo")?;
    let periodo: String = fila.get("periodo")?;
    Ok(Liquidacion {
        modelo: ModeloLiquidacion::desde_codigo(&modelo).ok_or_else(|| conversion("modelo", ErrorTexto(modelo)))?,
        periodo: PeriodoFiscal::new(
            fila.get("ejercicio")?,
            Periodo::desde_codigo(&periodo).ok_or_else(|| conversion("periodo", ErrorTexto(periodo)))?,
        ),
        resultado: decimal(fila, "resultado")?,
        a_compensar: decimal(fila, "a_compensar")?,
        fecha: fecha(fila, "fecha")?,
    })
}

#[derive(Debug)]
struct ErrorTexto(String);

impl std::fmt::Display for ErrorTexto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "valor desconocido «{}»", self.0)
    }
}

impl std::error::Error for ErrorTexto {}

impl RepositorioFiscal for BaseDatos {
    fn liquidaciones(&self, ejercicio: Option<i32>) -> Result<Vec<Liquidacion>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion
            .prepare_cached("SELECT * FROM liquidaciones WHERE ?1 IS NULL OR ejercicio = ?1 ORDER BY ejercicio, periodo, modelo")
            .map_err(error)?;
        let filas = consulta.query_map([ejercicio], liquidacion).map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)
    }

    fn guardar_liquidacion(&self, l: &Liquidacion) -> Result<(), ErrorRepositorio> {
        self.conexion()
            .execute(
                "INSERT INTO liquidaciones (modelo, ejercicio, periodo, resultado, a_compensar, fecha)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT (modelo, ejercicio, periodo) DO UPDATE SET resultado = excluded.resultado,
                    a_compensar = excluded.a_compensar, fecha = excluded.fecha",
                params![
                    l.modelo.codigo(),
                    l.periodo.ejercicio,
                    l.periodo.periodo.codigo(),
                    l.resultado.to_string(),
                    l.a_compensar.to_string(),
                    l.fecha.to_string()
                ],
            )
            .map(|_| ())
            .map_err(error)
    }

    fn borrar_liquidacion(&self, modelo: ModeloLiquidacion, periodo: PeriodoFiscal) -> Result<bool, ErrorRepositorio> {
        self.conexion()
            .execute(
                "DELETE FROM liquidaciones WHERE modelo = ?1 AND ejercicio = ?2 AND periodo = ?3",
                params![modelo.codigo(), periodo.ejercicio, periodo.periodo.codigo()],
            )
            .map(|n| n > 0)
            .map_err(error)
    }

    fn renumerar_documentos(&self, cambios: &[(i64, u32)]) -> Result<(), ErrorRepositorio> {
        let mut conexion = self.conexion();
        let tx = conexion.transaction().map_err(error)?;
        // Primero se liberan los números para no chocar con UNIQUE (tipo, serie, ejercicio, numero).
        for (id, _) in cambios {
            tx.execute("UPDATE documentos SET numero = NULL WHERE id = ?1", [id]).map_err(error)?;
        }
        for (id, numero) in cambios {
            tx.execute("UPDATE documentos SET numero = ?2 WHERE id = ?1", params![id, numero]).map_err(error)?;
        }
        tx.commit().map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use factora_app::RepositorioDocumentos;
    use factora_core::calculo::{Condiciones, RecargoVigente, calcular};
    use factora_core::documento::{DatosDocumento, Documento, Estado, TipoDocumento};
    use rust_decimal::Decimal;

    use super::*;

    fn f(m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    fn gasto(numero: u32) -> Documento {
        let datos = DatosDocumento::nuevo(TipoDocumento::Gasto, f(1, numero));
        Documento {
            id: 0,
            ejercicio: 2026,
            numero: Some(numero),
            estado: Estado::Emitido,
            totales: calcular(&[], &Condiciones::default(), &RecargoVigente),
            pendiente: Decimal::ZERO,
            datos,
            origenes: vec![],
            destino: None,
            rectifica: None,
            motivo: String::new(),
        }
    }

    #[test]
    fn ida_y_vuelta_de_un_bien() {
        let base = BaseDatos::en_memoria().unwrap();
        let mut lote = [gasto(1)];
        base.guardar_documentos(&mut lote).unwrap();
        let datos = DatosBien {
            fecha_inicio_uso: Some(f(2, 1)),
            iva: Decimal::from(21),
            anios: Some(4),
            gasto_id: Some(lote[0].id),
            fecha_baja: Some(f(12, 31)),
            importe_venta: Decimal::new(5050, 2),
            ..DatosBien::nuevo("Ordenador", f(1, 15), Decimal::from(1200), Decimal::from(25))
        };
        let mut bien = base.insertar_bien(&datos).unwrap();
        assert_eq!(base.obtener_bien(bien.id).unwrap(), Some(bien.clone()));
        bien.datos.descripcion = "Portátil".into();
        base.actualizar_bien(&bien).unwrap();
        assert_eq!(base.listar_bienes().unwrap(), [bien.clone()]);
        assert!(base.insertar_bien(&datos).is_err(), "un gasto solo puede originar un bien");
        // Borrar el gasto deja el bien sin vínculo.
        base.borrar_documento(lote[0].id).unwrap();
        assert_eq!(base.obtener_bien(bien.id).unwrap().unwrap().datos.gasto_id, None);
        assert!(base.borrar_bien(bien.id).unwrap());
        assert!(!base.borrar_bien(bien.id).unwrap());
    }

    #[test]
    fn liquidaciones_se_sustituyen_por_modelo_y_periodo() {
        let base = BaseDatos::en_memoria().unwrap();
        let mut l = Liquidacion {
            modelo: ModeloLiquidacion::Iva303,
            periodo: PeriodoFiscal::new(2026, Periodo::T4),
            resultado: Decimal::new(-12050, 2),
            a_compensar: Decimal::new(12050, 2),
            fecha: f(10, 20),
        };
        base.guardar_liquidacion(&l).unwrap();
        l.resultado = Decimal::ZERO;
        base.guardar_liquidacion(&l).unwrap();
        base.guardar_liquidacion(&Liquidacion { modelo: ModeloLiquidacion::Irpf130, ..l.clone() }).unwrap();
        assert_eq!(base.liquidaciones(Some(2026)).unwrap().len(), 2);
        assert!(base.liquidaciones(Some(2025)).unwrap().is_empty());
        assert_eq!(base.liquidaciones(None).unwrap()[1], l);
        assert!(base.borrar_liquidacion(ModeloLiquidacion::Iva303, l.periodo).unwrap());
        assert_eq!(base.liquidaciones(None).unwrap().len(), 1);
    }

    #[test]
    fn renumerar_intercambia_numeros_sin_chocar_con_la_unicidad() {
        let base = BaseDatos::en_memoria().unwrap();
        let mut lote = [gasto(1), gasto(2)];
        base.guardar_documentos(&mut lote).unwrap();
        base.renumerar_documentos(&[(lote[0].id, 2), (lote[1].id, 1)]).unwrap();
        assert_eq!(base.obtener_documento(lote[0].id).unwrap().unwrap().numero, Some(2));
        assert_eq!(base.obtener_documento(lote[1].id).unwrap().unwrap().numero, Some(1));
    }
}
