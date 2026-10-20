use factora_app::{ErrorRepositorio, RepositorioEmpresa};
use factora_core::empresa::DatosEmpresa;
use rusqlite::{OptionalExtension, Row, named_params};

use crate::{BaseDatos, error, json, texto_json};

fn desde_fila(fila: &Row<'_>) -> rusqlite::Result<DatosEmpresa> {
    Ok(DatosEmpresa {
        codigo: fila.get("codigo")?,
        nombre: fila.get("nombre")?,
        nombre_fiscal: fila.get("nombre_fiscal")?,
        nif: fila.get("nif")?,
        direccion: fila.get("direccion")?,
        codigo_postal: fila.get("codigo_postal")?,
        poblacion: fila.get("poblacion")?,
        provincia: fila.get("provincia")?,
        telefono: fila.get("telefono")?,
        email: fila.get("email")?,
        web: fila.get("web")?,
        iban: fila.get("iban")?,
        bic: fila.get("bic")?,
        recargo_equivalencia: fila.get("recargo_equivalencia")?,
        retencion: crate::decimal(fila, "retencion")?,
        tipos_iva: json(fila, "tipos_iva")?,
        ejercicio: fila.get("ejercicio")?,
        epigrafes_gasto: json(fila, "epigrafes_gasto")?,
        identificador_sepa: fila.get("identificador_sepa")?,
    })
}

impl RepositorioEmpresa for BaseDatos {
    fn obtener_empresa(&self) -> Result<Option<DatosEmpresa>, ErrorRepositorio> {
        self.conexion().query_row("SELECT * FROM empresa WHERE id = 1", [], desde_fila).optional().map_err(error)
    }

    fn guardar_empresa(&self, d: &DatosEmpresa) -> Result<(), ErrorRepositorio> {
        self.conexion()
            .execute(
                "INSERT INTO empresa (id, codigo, nombre, nombre_fiscal, nif, direccion, codigo_postal, poblacion,
                    provincia, telefono, email, web, iban, bic, recargo_equivalencia, retencion, tipos_iva,
                    ejercicio, epigrafes_gasto, identificador_sepa)
                 VALUES (1, :codigo, :nombre, :nombre_fiscal, :nif, :direccion, :codigo_postal, :poblacion,
                    :provincia, :telefono, :email, :web, :iban, :bic, :recargo, :retencion, :tipos_iva,
                    :ejercicio, :epigrafes, :identificador_sepa)
                 ON CONFLICT (id) DO UPDATE SET codigo = excluded.codigo, nombre = excluded.nombre,
                    nombre_fiscal = excluded.nombre_fiscal, nif = excluded.nif, direccion = excluded.direccion,
                    codigo_postal = excluded.codigo_postal, poblacion = excluded.poblacion,
                    provincia = excluded.provincia, telefono = excluded.telefono, email = excluded.email,
                    web = excluded.web, iban = excluded.iban, bic = excluded.bic,
                    recargo_equivalencia = excluded.recargo_equivalencia, retencion = excluded.retencion,
                    tipos_iva = excluded.tipos_iva, ejercicio = excluded.ejercicio,
                    epigrafes_gasto = excluded.epigrafes_gasto, identificador_sepa = excluded.identificador_sepa",
                named_params! {
                    ":codigo": d.codigo, ":nombre": d.nombre, ":nombre_fiscal": d.nombre_fiscal, ":nif": d.nif,
                    ":direccion": d.direccion, ":codigo_postal": d.codigo_postal, ":poblacion": d.poblacion,
                    ":provincia": d.provincia, ":telefono": d.telefono, ":email": d.email, ":web": d.web,
                    ":iban": d.iban, ":bic": d.bic, ":recargo": d.recargo_equivalencia,
                    ":retencion": d.retencion.to_string(), ":tipos_iva": texto_json(&d.tipos_iva)?,
                    ":ejercicio": d.ejercicio, ":epigrafes": texto_json(&d.epigrafes_gasto)?,
                    ":identificador_sepa": d.identificador_sepa,
                },
            )
            .map(|_| ())
            .map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use super::*;

    #[test]
    fn guarda_y_actualiza_la_unica_fila() {
        let base = BaseDatos::en_memoria().unwrap();
        assert_eq!(base.obtener_empresa().unwrap(), None);
        let mut datos = DatosEmpresa {
            codigo: "00001".into(),
            nombre: "ACME".into(),
            nif: "12345671F".into(),
            ejercicio: 2026,
            retencion: Decimal::new(75, 1),
            identificador_sepa: "ES98ZZZ12345671F".into(),
            ..Default::default()
        };
        base.guardar_empresa(&datos).unwrap();
        datos.tipos_iva = vec![Decimal::from(21), Decimal::new(55, 1)];
        base.guardar_empresa(&datos).unwrap();
        assert_eq!(base.obtener_empresa().unwrap(), Some(datos));
    }
}
