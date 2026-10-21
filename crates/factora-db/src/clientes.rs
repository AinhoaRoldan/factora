use factora_app::{ErrorRepositorio, RepositorioClientes};
use factora_core::cliente::{Cliente, DatosCliente};
use rusqlite::{OptionalExtension, Row, named_params};

use crate::{BaseDatos, error};

const COLUMNAS: &str = "id, codigo, nombre, nombre_fiscal, nif, pais, direccion, codigo_postal, poblacion, \
    provincia, telefono, email, tarifa, recargo_equivalencia, retiene, exento_iva, notas, agente_id, comision, ruta, \
    iban, bic, mandato_referencia, mandato_fecha, descuento";

fn desde_fila(fila: &Row<'_>) -> rusqlite::Result<Cliente> {
    Ok(Cliente {
        id: fila.get("id")?,
        datos: DatosCliente {
            codigo: fila.get("codigo")?,
            nombre: fila.get("nombre")?,
            nombre_fiscal: fila.get("nombre_fiscal")?,
            nif: fila.get("nif")?,
            pais: fila.get("pais")?,
            direccion: fila.get("direccion")?,
            codigo_postal: fila.get("codigo_postal")?,
            poblacion: fila.get("poblacion")?,
            provincia: fila.get("provincia")?,
            telefono: fila.get("telefono")?,
            email: fila.get("email")?,
            tarifa: fila.get("tarifa")?,
            recargo_equivalencia: fila.get("recargo_equivalencia")?,
            retiene: fila.get("retiene")?,
            exento_iva: fila.get("exento_iva")?,
            notas: fila.get("notas")?,
            agente_id: fila.get("agente_id")?,
            comision: crate::decimal(fila, "comision")?,
            descuento: crate::decimal(fila, "descuento")?,
            ruta: fila.get("ruta")?,
            iban: fila.get("iban")?,
            bic: fila.get("bic")?,
            mandato_referencia: fila.get("mandato_referencia")?,
            mandato_fecha: {
                let texto: Option<String> = fila.get("mandato_fecha")?;
                texto.map(|t| t.parse().map_err(|e| crate::conversion("mandato_fecha", e))).transpose()?
            },
        },
    })
}

impl RepositorioClientes for BaseDatos {
    fn listar(&self, filtro: &str) -> Result<Vec<Cliente>, ErrorRepositorio> {
        let patron = format!("%{}%", filtro.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"));
        let conexion = self.conexion();
        let mut consulta = conexion
            .prepare_cached(&format!(
                "SELECT {COLUMNAS} FROM clientes
                 WHERE codigo LIKE :p ESCAPE '\\' OR nombre LIKE :p ESCAPE '\\'
                    OR nombre_fiscal LIKE :p ESCAPE '\\' OR nif LIKE :p ESCAPE '\\'
                 ORDER BY codigo"
            ))
            .map_err(error)?;
        let filas = consulta.query_map(named_params! { ":p": patron }, desde_fila).map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)
    }

    fn obtener(&self, id: i64) -> Result<Option<Cliente>, ErrorRepositorio> {
        self.conexion()
            .query_row(&format!("SELECT {COLUMNAS} FROM clientes WHERE id = ?1"), [id], desde_fila)
            .optional()
            .map_err(error)
    }

    fn obtener_por_codigo(&self, codigo: &str) -> Result<Option<Cliente>, ErrorRepositorio> {
        self.conexion()
            .query_row(&format!("SELECT {COLUMNAS} FROM clientes WHERE codigo = ?1"), [codigo], desde_fila)
            .optional()
            .map_err(error)
    }

    fn codigos(&self) -> Result<Vec<String>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion.prepare_cached("SELECT codigo FROM clientes").map_err(error)?;
        let filas = consulta.query_map([], |f| f.get(0)).map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)
    }

    fn insertar(&self, d: &DatosCliente) -> Result<Cliente, ErrorRepositorio> {
        let conexion = self.conexion();
        conexion
            .execute(
                "INSERT INTO clientes (codigo, nombre, nombre_fiscal, nif, pais, direccion, codigo_postal,
                    poblacion, provincia, telefono, email, tarifa, recargo_equivalencia, retiene, exento_iva, notas,
                    agente_id, comision, ruta, iban, bic, mandato_referencia, mandato_fecha, descuento)
                 VALUES (:codigo, :nombre, :nombre_fiscal, :nif, :pais, :direccion, :codigo_postal,
                    :poblacion, :provincia, :telefono, :email, :tarifa, :recargo, :retiene, :exento, :notas,
                    :agente_id, :comision, :ruta, :iban, :bic, :mandato_referencia, :mandato_fecha, :descuento)",
                parametros(d, &d.comision.to_string(), &d.descuento.to_string(), &d.mandato_fecha.map(|f| f.to_string())).as_slice(),
            )
            .map_err(error)?;
        Ok(Cliente { id: conexion.last_insert_rowid(), datos: d.clone() })
    }

    fn actualizar(&self, cliente: &Cliente) -> Result<(), ErrorRepositorio> {
        let comision = cliente.datos.comision.to_string();
        let descuento = cliente.datos.descuento.to_string();
        let mandato_fecha = cliente.datos.mandato_fecha.map(|f| f.to_string());
        let mut params = parametros(&cliente.datos, &comision, &descuento, &mandato_fecha);
        params.push((":id", &cliente.id));
        self.conexion()
            .execute(
                "UPDATE clientes SET codigo = :codigo, nombre = :nombre, nombre_fiscal = :nombre_fiscal,
                    nif = :nif, pais = :pais, direccion = :direccion, codigo_postal = :codigo_postal,
                    poblacion = :poblacion, provincia = :provincia, telefono = :telefono, email = :email,
                    tarifa = :tarifa, recargo_equivalencia = :recargo, retiene = :retiene,
                    exento_iva = :exento, notas = :notas, agente_id = :agente_id, comision = :comision, ruta = :ruta,
                    iban = :iban, bic = :bic, mandato_referencia = :mandato_referencia, mandato_fecha = :mandato_fecha,
                    descuento = :descuento
                 WHERE id = :id",
                params.as_slice(),
            )
            .map(|_| ())
            .map_err(error)
    }

    fn borrar(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        self.conexion()
            .execute("DELETE FROM clientes WHERE id = ?1", [id])
            .map(|n| n > 0)
            .map_err(error)
    }
}

/// `comision`, `descuento` y `mandato_fecha` van aparte porque los decimales y la fecha se guardan como texto.
fn parametros<'a>(
    d: &'a DatosCliente,
    comision: &'a dyn rusqlite::ToSql,
    descuento: &'a dyn rusqlite::ToSql,
    mandato_fecha: &'a dyn rusqlite::ToSql,
) -> Vec<(&'static str, &'a dyn rusqlite::ToSql)> {
    vec![
        (":agente_id", &d.agente_id),
        (":comision", comision),
        (":descuento", descuento),
        (":ruta", &d.ruta),
        (":codigo", &d.codigo),
        (":nombre", &d.nombre),
        (":nombre_fiscal", &d.nombre_fiscal),
        (":nif", &d.nif),
        (":pais", &d.pais),
        (":direccion", &d.direccion),
        (":codigo_postal", &d.codigo_postal),
        (":poblacion", &d.poblacion),
        (":provincia", &d.provincia),
        (":telefono", &d.telefono),
        (":email", &d.email),
        (":tarifa", &d.tarifa),
        (":recargo", &d.recargo_equivalencia),
        (":retiene", &d.retiene),
        (":exento", &d.exento_iva),
        (":notas", &d.notas),
        (":iban", &d.iban),
        (":bic", &d.bic),
        (":mandato_referencia", &d.mandato_referencia),
        (":mandato_fecha", mandato_fecha),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn datos(codigo: &str, nombre: &str, nif: &str) -> DatosCliente {
        DatosCliente {
            codigo: codigo.into(),
            nombre: nombre.into(),
            nif: nif.into(),
            pais: "ES".into(),
            tarifa: 1,
            ..Default::default()
        }
    }

    #[test]
    fn ida_y_vuelta_completa() {
        let base = BaseDatos::en_memoria().unwrap();
        let mut d = datos("000001", "Ferretería Núñez", "75546719E");
        d.recargo_equivalencia = true;
        d.codigo_postal = "21240".into();
        d.iban = "ES9121000418450200051332".into();
        d.mandato_referencia = "M-1".into();
        d.mandato_fecha = chrono::NaiveDate::from_ymd_opt(2026, 1, 15);
        d.descuento = rust_decimal::Decimal::new(75, 1);
        let creado = base.insertar(&d).unwrap();
        assert_eq!(base.obtener(creado.id).unwrap(), Some(creado.clone()));
        assert_eq!(base.obtener_por_codigo("000001").unwrap(), Some(creado));
    }

    #[test]
    fn filtra_por_codigo_nombre_y_nif_sin_comodines() {
        let base = BaseDatos::en_memoria().unwrap();
        base.insertar(&datos("000002", "Beta", "12345671F")).unwrap();
        base.insertar(&datos("000001", "Alfa 100%", "")).unwrap();
        let nombres = |f: &str| base.listar(f).unwrap().into_iter().map(|c| c.datos.nombre).collect::<Vec<_>>();
        assert_eq!(nombres(""), vec!["Alfa 100%", "Beta"]);
        assert_eq!(nombres("beta"), vec!["Beta"]);
        assert_eq!(nombres("12345"), vec!["Beta"]);
        assert_eq!(nombres("%"), vec!["Alfa 100%"]);
    }

    #[test]
    fn actualizar_y_borrar() {
        let base = BaseDatos::en_memoria().unwrap();
        let mut c = base.insertar(&datos("000001", "Alfa", "")).unwrap();
        c.datos.nombre = "Alfa SL".into();
        c.datos.descuento = rust_decimal::Decimal::TEN;
        base.actualizar(&c).unwrap();
        assert_eq!(base.obtener(c.id).unwrap().unwrap().datos, c.datos);
        assert!(base.borrar(c.id).unwrap());
        assert!(!base.borrar(c.id).unwrap());
    }

    #[test]
    fn codigo_unico_en_la_base() {
        let base = BaseDatos::en_memoria().unwrap();
        base.insertar(&datos("000001", "Alfa", "")).unwrap();
        assert!(base.insertar(&datos("000001", "Otro", "")).is_err());
    }
}
