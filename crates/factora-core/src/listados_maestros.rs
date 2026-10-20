//! Listados de los ficheros maestros (menú Listados de FactuCont): tarifa de precios,
//! existencias, inventario valorado y fichas de clientes y proveedores. Funciones puras que
//! devuelven el [`Informe`] genérico (PDF o CSV sin código específico).

use std::collections::HashMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;

use crate::articulo::{Articulo, convertir_precio};
use crate::cliente::Cliente;
use crate::dinero::{euros, formato_es, redondear};
use crate::documento::Documento;
use crate::informes::{Columna, Informe};
use crate::proveedor::Proveedor;

fn columnas(definicion: &[(&str, bool)]) -> Vec<Columna> {
    definicion.iter().map(|(t, n)| Columna { titulo: (*t).into(), numerica: *n }).collect()
}

fn cantidad(valor: Decimal) -> String {
    formato_es(valor.normalize())
}

/// Artículos ordenados por familia y código (los sin familia, al final).
fn por_familia(articulos: &[Articulo]) -> Vec<&Articulo> {
    let mut lista: Vec<&Articulo> = articulos.iter().collect();
    lista.sort_by(|a, b| {
        (a.datos.familia.is_empty(), a.datos.familia.to_lowercase(), &a.datos.codigo)
            .cmp(&(b.datos.familia.is_empty(), b.datos.familia.to_lowercase(), &b.datos.codigo))
    });
    lista
}

/// Texto de los filtros para el subtítulo.
pub fn descripcion_filtros(familia: Option<&str>, proveedor: Option<&str>) -> String {
    match (familia, proveedor) {
        (Some(f), Some(p)) => format!("Familia {f} · Proveedor {p}"),
        (Some(f), None) => format!("Familia {f}"),
        (None, Some(p)) => format!("Proveedor {p}"),
        (None, None) => "Todos los artículos".into(),
    }
}

// ---------------------------------------------------------------- Tarifa de precios

/// Precio de un artículo en la tarifa (0 = compra, 1 a 3 = venta), con o sin IVA, a céntimos.
pub fn precio(articulo: &Articulo, tarifa: u8, con_iva: bool) -> Decimal {
    let d = &articulo.datos;
    let base = match tarifa {
        0 => d.precio_compra,
        t => d.tarifas[usize::from(t.clamp(1, 3)) - 1].precio,
    };
    redondear(convertir_precio(base, d.iva, d.iva_incluido, con_iva))
}

/// Tarifa de precios ordenada por familia y código.
/// **Diferencia intencionada**: FactuCont lista el precio tal como está guardado; Factora deja
/// elegir con o sin IVA (convirtiendo los artículos que lo guardan al revés) y muestra el tipo.
pub fn tarifa_precios(articulos: &[Articulo], tarifa: u8, con_iva: bool, filtros: &str) -> Informe {
    let nombre_tarifa = if tarifa == 0 { "Precio de compra".to_string() } else { format!("Tarifa {}", tarifa.clamp(1, 3)) };
    let filas = por_familia(articulos)
        .into_iter()
        .map(|a| {
            vec![
                a.datos.codigo.clone(),
                a.datos.descripcion.clone(),
                a.datos.familia.clone(),
                format!("{} %", formato_es(a.datos.iva.normalize())),
                euros(precio(a, tarifa, con_iva)),
            ]
        })
        .collect();
    Informe {
        titulo: "Tarifa de precios".into(),
        subtitulo: format!("{nombre_tarifa} · {} · {filtros}", if con_iva { "IVA incluido" } else { "Sin IVA" }),
        columnas: columnas(&[("Código", false), ("Descripción", false), ("Familia", false), ("IVA", true), ("Precio", true)]),
        filas,
        totales: Some(vec![format!("{} artículos", articulos.len()), String::new(), String::new(), String::new(), String::new()]),
    }
}

// ---------------------------------------------------------------- Existencias

/// Listado de existencias con el mínimo y lo que falta para alcanzarlo.
/// «Bajo mínimos» = existencias estrictamente menores que el mínimo (igual que la ficha).
pub fn existencias(articulos: &[Articulo], solo_bajo_minimos: bool, ignorar_sin_existencias: bool, filtros: &str) -> Informe {
    let elegidos: Vec<&Articulo> = por_familia(articulos)
        .into_iter()
        .filter(|a| !solo_bajo_minimos || a.bajo_minimos())
        .filter(|a| !ignorar_sin_existencias || a.existencias > Decimal::ZERO)
        .collect();
    let filas = elegidos
        .iter()
        .map(|a| {
            let falta = if a.bajo_minimos() { cantidad(a.datos.existencias_minimas - a.existencias) } else { String::new() };
            vec![
                a.datos.codigo.clone(),
                a.datos.descripcion.clone(),
                a.datos.familia.clone(),
                cantidad(a.existencias),
                cantidad(a.datos.existencias_minimas),
                falta,
            ]
        })
        .collect();
    let bajo = elegidos.iter().filter(|a| a.bajo_minimos()).count();
    Informe {
        titulo: if solo_bajo_minimos { "Artículos bajo mínimos".into() } else { "Listado de existencias".into() },
        subtitulo: filtros.into(),
        columnas: columnas(&[
            ("Código", false),
            ("Descripción", false),
            ("Familia", false),
            ("Existencias", true),
            ("Mínimo", true),
            ("Falta", true),
        ]),
        filas,
        totales: Some(vec![
            format!("{} artículos", elegidos.len()),
            format!("{bajo} bajo mínimos"),
            String::new(),
            cantidad(elegidos.iter().map(|a| a.existencias).sum()),
            String::new(),
            String::new(),
        ]),
    }
}

// ---------------------------------------------------------------- Inventario valorado

/// Existencias a una fecha pasada: las actuales menos los movimientos de los documentos
/// posteriores a esa fecha. **Diferencia intencionada**: FactuCont solo valora las actuales.
pub fn existencias_a_fecha(articulos: &[Articulo], documentos: &[Documento], fecha: NaiveDate) -> Vec<Articulo> {
    let mut posteriores: HashMap<i64, Decimal> = HashMap::new();
    for d in documentos.iter().filter(|d| d.datos.fecha > fecha) {
        for (id, movimiento) in d.movimientos_stock() {
            *posteriores.entry(id).or_default() += movimiento;
        }
    }
    articulos
        .iter()
        .map(|a| Articulo { existencias: a.existencias - posteriores.get(&a.id).copied().unwrap_or_default(), ..a.clone() })
        .collect()
}

/// Inventario valorado: existencias × precio de compra (con IVA si se pide). Se ignoran los
/// artículos con existencias nulas o negativas.
pub fn inventario(articulos: &[Articulo], con_iva: bool, fecha: Option<NaiveDate>, filtros: &str) -> Informe {
    let elegidos: Vec<&Articulo> = por_familia(articulos).into_iter().filter(|a| a.existencias > Decimal::ZERO).collect();
    let mut total = Decimal::ZERO;
    let filas = elegidos
        .iter()
        .map(|a| {
            let coste = precio(a, 0, con_iva);
            let importe = redondear(coste * a.existencias);
            total += importe;
            vec![a.datos.codigo.clone(), a.datos.descripcion.clone(), cantidad(a.existencias), euros(coste), euros(importe)]
        })
        .collect();
    let fecha = fecha.map_or_else(|| "Existencias actuales".to_string(), |f| format!("Existencias al {}", f.format("%d/%m/%Y")));
    Informe {
        titulo: "Inventario valorado".into(),
        subtitulo: format!("{fecha} · Precio de compra {} · {filtros}", if con_iva { "con IVA" } else { "sin IVA" }),
        columnas: columnas(&[("Código", false), ("Descripción", false), ("Existencias", true), ("Precio", true), ("Importe", true)]),
        filas,
        totales: Some(vec![format!("{} artículos", elegidos.len()), String::new(), String::new(), String::new(), euros(total)]),
    }
}

// ---------------------------------------------------------------- Clientes y proveedores

fn poblacion(cp: &str, poblacion: &str) -> String {
    [cp, poblacion].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" ")
}

/// Fichas de clientes. **Diferencia intencionada**: columnas fijas (las del recuadro «Detallar»
/// de FactuCont más habituales); para elegir otras, exportar a CSV.
pub fn listado_clientes(clientes: &[Cliente], filtros: &str) -> Informe {
    Informe {
        titulo: "Listado de clientes".into(),
        subtitulo: filtros.into(),
        columnas: columnas(&[
            ("Código", false),
            ("Nombre", false),
            ("NIF", false),
            ("Dirección", false),
            ("Población", false),
            ("Teléfono", false),
            ("Correo", false),
        ]),
        filas: clientes
            .iter()
            .map(|c| {
                let d = &c.datos;
                vec![
                    d.codigo.clone(),
                    d.nombre.clone(),
                    d.nif.clone(),
                    d.direccion.clone(),
                    poblacion(&d.codigo_postal, &d.poblacion),
                    d.telefono.clone(),
                    d.email.clone(),
                ]
            })
            .collect(),
        totales: Some(vec![format!("{} clientes", clientes.len()), String::new(), String::new(), String::new(), String::new(), String::new(), String::new()]),
    }
}

pub fn listado_proveedores(proveedores: &[Proveedor]) -> Informe {
    Informe {
        titulo: "Listado de proveedores".into(),
        subtitulo: "Todos los proveedores".into(),
        columnas: columnas(&[
            ("Código", false),
            ("Nombre", false),
            ("NIF", false),
            ("Población", false),
            ("Contacto", false),
            ("Teléfono", false),
            ("Correo", false),
        ]),
        filas: proveedores
            .iter()
            .map(|p| {
                let d = &p.datos;
                vec![
                    d.codigo.clone(),
                    d.nombre.clone(),
                    d.nif.clone(),
                    poblacion(&d.codigo_postal, &d.poblacion),
                    d.contacto.clone(),
                    d.telefono.clone(),
                    d.email.clone(),
                ]
            })
            .collect(),
        totales: Some(vec![
            format!("{} proveedores", proveedores.len()),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        ]),
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::articulo::{DatosArticulo, Tarifa};
    use crate::calculo::{Condiciones, RecargoVigente, calcular};
    use crate::cliente::DatosCliente;
    use crate::documento::{DatosDocumento, Estado, Linea, TipoDocumento};
    use crate::proveedor::DatosProveedor;

    fn articulo(id: i64, codigo: &str, familia: &str, existencias: Decimal, minimo: Decimal) -> Articulo {
        let mut datos = DatosArticulo {
            codigo: codigo.into(),
            descripcion: format!("Artículo {codigo}"),
            familia: familia.into(),
            precio_compra: dec!(10),
            existencias_minimas: minimo,
            ..Default::default()
        };
        datos.tarifas[0] = Tarifa { margen: None, precio: dec!(20) };
        Articulo { id, datos, existencias }
    }

    fn muestra() -> Vec<Articulo> {
        vec![articulo(1, "B", "", dec!(5), dec!(0)), articulo(2, "A", "Tornillería", dec!(2), dec!(10)), articulo(3, "C", "Herramientas", dec!(-1), dec!(0))]
    }

    #[test]
    fn tarifa_por_familia_con_y_sin_iva() {
        let t = tarifa_precios(&muestra(), 1, true, "Todos los artículos");
        let codigos: Vec<_> = t.filas.iter().map(|f| f[0].as_str()).collect();
        assert_eq!(codigos, ["C", "A", "B"], "por familia; sin familia al final");
        assert_eq!(t.filas[0][4], "24,20 €");
        assert_eq!(t.subtitulo, "Tarifa 1 · IVA incluido · Todos los artículos");
        let compra = tarifa_precios(&muestra(), 0, false, "");
        assert_eq!(compra.filas[0][4], "10,00 €");
        assert!(compra.subtitulo.starts_with("Precio de compra · Sin IVA"));
    }

    #[test]
    fn existencias_y_bajo_minimos() {
        let todas = existencias(&muestra(), false, false, "");
        assert_eq!(todas.filas.len(), 3);
        assert_eq!(todas.filas[1][5], "8", "a A le faltan 8 para el mínimo");
        assert_eq!(todas.totales.as_ref().unwrap()[1], "2 bajo mínimos", "también C: existencias negativas con mínimo 0");
        let bajo = existencias(&muestra(), true, false, "");
        assert_eq!((bajo.titulo.as_str(), bajo.filas.len()), ("Artículos bajo mínimos", 2));
        assert_eq!(existencias(&muestra(), false, true, "").filas.len(), 2, "sin la C, con existencias negativas");
    }

    #[test]
    fn inventario_valorado_y_a_una_fecha() {
        let inv = inventario(&muestra(), false, None, "");
        assert_eq!(inv.filas.len(), 2, "ignora existencias negativas");
        assert_eq!(inv.totales.as_ref().unwrap()[4], "70,00 €");
        assert_eq!(inventario(&muestra(), true, None, "").totales.unwrap()[4], "84,70 €");

        // Una venta de 3 unidades de B el 1 de marzo: al 28 de febrero había 8.
        let mut datos = DatosDocumento::nuevo(TipoDocumento::Factura, NaiveDate::from_ymd_opt(2026, 3, 1).unwrap());
        datos.lineas = vec![Linea { articulo_id: Some(1), codigo: "B".into(), cantidad: dec!(3), precio: dec!(20), iva: dec!(21), ..Default::default() }];
        let totales = calcular(&datos.lineas_calculo(), &Condiciones::default(), &RecargoVigente);
        let venta = Documento { id: 1, ejercicio: 2026, numero: Some(1), estado: Estado::Emitido, pendiente: totales.total, totales, datos, origenes: vec![], destino: None, rectifica: None, motivo: String::new() };
        let antes = existencias_a_fecha(&muestra(), std::slice::from_ref(&venta), NaiveDate::from_ymd_opt(2026, 2, 28).unwrap());
        assert_eq!(antes[0].existencias, dec!(8));
        let despues = existencias_a_fecha(&muestra(), &[venta], NaiveDate::from_ymd_opt(2026, 3, 1).unwrap());
        assert_eq!(despues[0].existencias, dec!(5));
        let informe = inventario(&antes, false, NaiveDate::from_ymd_opt(2026, 2, 28), "");
        assert!(informe.subtitulo.starts_with("Existencias al 28/02/2026"));
    }

    #[test]
    fn fichas_de_clientes_y_proveedores() {
        let c = Cliente { id: 1, datos: DatosCliente { codigo: "000001".into(), nombre: "Ana".into(), codigo_postal: "21240".into(), poblacion: "Aroche".into(), ..Default::default() } };
        let l = listado_clientes(&[c], "Todos");
        assert_eq!(l.filas[0][4], "21240 Aroche");
        assert_eq!(l.totales.unwrap()[0], "1 clientes");
        let p = Proveedor { id: 1, datos: DatosProveedor { codigo: "000001".into(), nombre: "Suministros".into(), contacto: "Juan".into(), ..Default::default() } };
        assert_eq!(listado_proveedores(&[p]).filas[0][4], "Juan");
        assert_eq!(descripcion_filtros(Some("F"), None), "Familia F");
    }
}
