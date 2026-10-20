use factora_app::{ErrorRepositorio, RepositorioProveedores};
use factora_core::proveedor::{DatosProveedor, Proveedor};
use rusqlite::{OptionalExtension, Row, named_params};

use crate::{BaseDatos, decimal, error, patron_like};

const COLUMNAS: &str = "id, codigo, nombre, nombre_fiscal, nif, pais, direccion, codigo_postal, poblacion, provincia, \
    telefono, email, web, contacto, iban, bic, epigrafe, retencion, exento_iva, notas";

fn desde_fila(fila: &Row<'_>) -> rusqlite::Result<Proveedor> {
    Ok(Proveedor {
        id: fila.get("id")?,
        datos: DatosProveedor {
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
            web: fila.get("web")?,
            contacto: fila.get("contacto")?,
            iban: fila.get("iban")?,
            bic: fila.get("bic")?,
            epigrafe: fila.get::<_, Option<i64>>("epigrafe")?.map(|e| e as usize),
            retencion: decimal(fila, "retencion")?,
            exento_iva: fila.get("exento_iva")?,
            notas: fila.get("notas")?,
        },
    })
}

/// Sentencia de alta o modificación con los mismos parámetros con nombre.
fn guardar(base: &BaseDatos, d: &DatosProveedor, id: Option<i64>) -> Result<i64, ErrorRepositorio> {
    let conexion = base.conexion();
    let parametros = named_params! {
        ":id": id, ":codigo": d.codigo, ":nombre": d.nombre, ":nombre_fiscal": d.nombre_fiscal, ":nif": d.nif,
        ":pais": d.pais, ":direccion": d.direccion, ":codigo_postal": d.codigo_postal, ":poblacion": d.poblacion,
        ":provincia": d.provincia, ":telefono": d.telefono, ":email": d.email, ":web": d.web,
        ":contacto": d.contacto, ":iban": d.iban, ":bic": d.bic, ":epigrafe": d.epigrafe.map(|e| e as i64),
        ":retencion": d.retencion.to_string(), ":exento_iva": d.exento_iva, ":notas": d.notas,
    };
    let columnas = COLUMNAS.split(',').map(str::trim).filter(|c| *c != "id").collect::<Vec<_>>();
    let sql = match id {
        None => format!(
            "INSERT INTO proveedores ({}) VALUES ({})",
            columnas.join(", "),
            columnas.iter().map(|c| format!(":{c}")).collect::<Vec<_>>().join(", ")
        ),
        Some(_) => format!(
            "UPDATE proveedores SET {} WHERE id = :id",
            columnas.iter().map(|c| format!("{c} = :{c}")).collect::<Vec<_>>().join(", ")
        ),
    };
    // `:id` solo aparece en el UPDATE; en el INSERT se omite de los parámetros.
    let parametros: Vec<_> = parametros.iter().filter(|(n, _)| id.is_some() || *n != ":id").copied().collect();
    conexion.execute(&sql, parametros.as_slice()).map_err(error)?;
    Ok(id.unwrap_or_else(|| conexion.last_insert_rowid()))
}

impl RepositorioProveedores for BaseDatos {
    fn listar_proveedores(&self, filtro: &str) -> Result<Vec<Proveedor>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion
            .prepare_cached(&format!(
                "SELECT {COLUMNAS} FROM proveedores
                 WHERE codigo LIKE :p ESCAPE '\\' OR nombre LIKE :p ESCAPE '\\'
                    OR nombre_fiscal LIKE :p ESCAPE '\\' OR nif LIKE :p ESCAPE '\\'
                 ORDER BY codigo"
            ))
            .map_err(error)?;
        let filas = consulta.query_map(named_params! { ":p": patron_like(filtro) }, desde_fila).map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)
    }

    fn obtener_proveedor(&self, id: i64) -> Result<Option<Proveedor>, ErrorRepositorio> {
        self.conexion()
            .query_row(&format!("SELECT {COLUMNAS} FROM proveedores WHERE id = ?1"), [id], desde_fila)
            .optional()
            .map_err(error)
    }

    fn obtener_proveedor_por_codigo(&self, codigo: &str) -> Result<Option<Proveedor>, ErrorRepositorio> {
        self.conexion()
            .query_row(&format!("SELECT {COLUMNAS} FROM proveedores WHERE codigo = ?1"), [codigo], desde_fila)
            .optional()
            .map_err(error)
    }

    fn codigos_proveedores(&self) -> Result<Vec<String>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion.prepare_cached("SELECT codigo FROM proveedores").map_err(error)?;
        let filas = consulta.query_map([], |f| f.get(0)).map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)
    }

    fn insertar_proveedor(&self, datos: &DatosProveedor) -> Result<Proveedor, ErrorRepositorio> {
        let id = guardar(self, datos, None)?;
        Ok(Proveedor { id, datos: datos.clone() })
    }

    fn actualizar_proveedor(&self, proveedor: &Proveedor) -> Result<(), ErrorRepositorio> {
        guardar(self, &proveedor.datos, Some(proveedor.id)).map(|_| ())
    }

    fn borrar_proveedor(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        self.conexion().execute("DELETE FROM proveedores WHERE id = ?1", [id]).map(|n| n > 0).map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use super::*;

    fn datos(codigo: &str, nombre: &str) -> DatosProveedor {
        DatosProveedor { codigo: codigo.into(), nombre: nombre.into(), pais: "ES".into(), ..Default::default() }
    }

    #[test]
    fn ida_y_vuelta_filtro_y_borrado() {
        let base = BaseDatos::en_memoria().unwrap();
        let mut d = datos("000001", "Suministros Sur");
        d.nif = "B12345674".into();
        d.iban = "ES9121000418450200051332".into();
        d.epigrafe = Some(3);
        d.retencion = Decimal::new(15, 0);
        d.exento_iva = true;
        let p = base.insertar_proveedor(&d).unwrap();
        base.insertar_proveedor(&datos("000002", "Alfa 100%")).unwrap();
        assert_eq!(base.obtener_proveedor(p.id).unwrap(), Some(p.clone()));
        assert_eq!(base.obtener_proveedor_por_codigo("000001").unwrap(), Some(p.clone()));
        assert_eq!(base.listar_proveedores("b1234").unwrap().len(), 1);
        assert_eq!(base.listar_proveedores("%").unwrap()[0].datos.nombre, "Alfa 100%");
        assert_eq!(base.codigos_proveedores().unwrap().len(), 2);

        let mut cambiado = p.clone();
        cambiado.datos.epigrafe = None;
        base.actualizar_proveedor(&cambiado).unwrap();
        assert_eq!(base.obtener_proveedor(p.id).unwrap(), Some(cambiado));
        assert!(base.insertar_proveedor(&datos("000001", "Repetido")).is_err());
        assert!(base.borrar_proveedor(p.id).unwrap());
        assert!(!base.borrar_proveedor(p.id).unwrap());
    }
}
