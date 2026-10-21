//! Impresión de documentos: prepara los datos (ya formateados en español) y los entrega a un
//! [`Maquetador`] (adaptador: Typst en `factora-print`) junto con la plantilla de la empresa.

use std::sync::Arc;

use factora_core::dinero::{euros, formato_es};
use factora_core::documento::{Documento, Estado, TipoDocumento};
use factora_core::empresa::DatosEmpresa;
use factora_core::iban;
use factora_core::impresion::{self, Ejemplar, OpcionesImpresion, VariantesImpresion};
use factora_core::informes::Informe;
use serde::Serialize;

use crate::error::{ErrorApp, ErrorRepositorio};
use crate::etiquetas::EtiquetasImprimibles;
use crate::recibos::RecibosImprimibles;
use crate::{RepositorioConfiguracion, RepositorioDocumentos, RepositorioEmpresa, RepositorioVariantes, RepositorioVerifactu};

/// Puerto: convierte datos y plantilla en un PDF.
pub trait Maquetador: Send + Sync {
    /// Plantilla incorporada para un tipo de documento.
    fn plantilla_por_defecto(&self, tipo: TipoDocumento) -> &'static str;
    /// Genera el PDF. `plantilla` es el código fuente de la plantilla a usar.
    fn documento(&self, plantilla: &str, datos: &DocumentoImprimible) -> Result<Vec<u8>, String>;
    /// PDF de un listado o estadística (tabla genérica) con la cabecera de la empresa.
    fn informe(&self, empresa: &str, informe: &Informe) -> Result<Vec<u8>, String>;
    /// PDF de recibos de cobro (plantilla de recibos).
    fn recibos(&self, _datos: &RecibosImprimibles) -> Result<Vec<u8>, String> {
        Err("este programa no sabe imprimir recibos".into())
    }
    /// PDF de una tirada de etiquetas sobre hojas A4.
    fn etiquetas(&self, _datos: &EtiquetasImprimibles) -> Result<Vec<u8>, String> {
        Err("este programa no sabe imprimir etiquetas".into())
    }
}

/// Puerto: plantillas personalizadas y contador de impresiones.
pub trait RepositorioImpresion: Send + Sync {
    fn plantilla(&self, tipo: TipoDocumento) -> Result<Option<String>, ErrorRepositorio>;
    fn guardar_plantilla(&self, tipo: TipoDocumento, contenido: &str) -> Result<(), ErrorRepositorio>;
    fn borrar_plantilla(&self, tipo: TipoDocumento) -> Result<(), ErrorRepositorio>;
    fn impresiones(&self, documento_id: i64) -> Result<u32, ErrorRepositorio>;
    fn anotar_impresion(&self, documento_id: i64) -> Result<(), ErrorRepositorio>;
}

/// Maquetador ausente: el adaptador de escritorio o MCP debe inyectar uno real.
struct SinMaquetador;

impl Maquetador for SinMaquetador {
    fn plantilla_por_defecto(&self, _: TipoDocumento) -> &'static str {
        ""
    }
    fn documento(&self, _: &str, _: &DocumentoImprimible) -> Result<Vec<u8>, String> {
        Err("la impresión no está disponible en este programa".into())
    }
    fn informe(&self, _: &str, _: &Informe) -> Result<Vec<u8>, String> {
        Err("la impresión no está disponible en este programa".into())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct EmpresaImprimible {
    pub nombre: String,
    pub nif: String,
    pub direccion: String,
    pub poblacion: String,
    pub telefono: String,
    pub email: String,
    pub web: String,
    pub iban: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct TerceroImprimible {
    pub nombre: String,
    pub nif: String,
    pub direccion: String,
    pub poblacion: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct LineaImprimible {
    pub codigo: String,
    pub descripcion: String,
    pub comentario: bool,
    pub cantidad: String,
    pub precio: String,
    pub descuento: String,
    pub iva: String,
    pub importe: String,
    /// Talla, color, lote y caducidad ("dd/mm/aaaa"): vacíos si la empresa no los usa o la línea
    /// no los lleva.
    pub talla: String,
    pub color: String,
    pub lote: String,
    pub caducidad: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct GrupoImprimible {
    pub iva: String,
    pub base: String,
    pub cuota_iva: String,
    pub recargo: String,
    pub cuota_recargo: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct PlazoImprimible {
    pub vencimiento: String,
    pub importe: String,
    pub pagado: bool,
}

/// Datos que recibe la plantilla. Todos los importes van ya formateados ("1.234,50 €").
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DocumentoImprimible {
    /// "FACTURA", "ALBARÁN", "FACTURA RECTIFICATIVA"…
    pub titulo: String,
    pub numero: String,
    pub fecha: String,
    pub fecha_operacion: Option<String>,
    pub empresa: EmpresaImprimible,
    pub tercero: TerceroImprimible,
    pub lineas: Vec<LineaImprimible>,
    pub hay_descuentos: bool,
    /// Alguna línea lleva talla, color o lote (solo si la empresa usa tallas, colores o
    /// trazabilidad): la plantilla añade sus columnas.
    pub hay_tallas: bool,
    pub hay_colores: bool,
    pub hay_lotes: bool,
    pub grupos: Vec<GrupoImprimible>,
    pub hay_recargo: bool,
    pub descuento_general: Option<String>,
    pub base_imponible: String,
    pub cuota_iva: String,
    pub cuota_recargo: String,
    pub retencion: Option<String>,
    pub total: String,
    pub forma_pago: Option<String>,
    pub plazos: Vec<PlazoImprimible>,
    pub notas: String,
    /// "Rectifica la factura … Motivo: …" o "ANULADA: motivo".
    pub aviso: Option<String>,
    /// Una página por ejemplar: "ORIGINAL" y los textos de copia y duplicado de la configuración
    /// ("COPIA", "DUPLICADO" por omisión).
    pub ejemplares: Vec<String>,
    /// URL del código QR de Veri*factu (facturas y tiques registrados).
    pub qr: Option<String>,
}

fn fecha(f: chrono::NaiveDate) -> String {
    f.format("%d/%m/%Y").to_string()
}

/// Precio con al menos dos decimales (10 → "10,00", 0,155 → "0,155").
fn precio(p: rust_decimal::Decimal) -> String {
    let mut p = p.normalize();
    if p.scale() < 2 {
        p.rescale(2);
    }
    formato_es(p)
}

fn porcentaje(p: rust_decimal::Decimal) -> String {
    format!("{} %", formato_es(p.normalize()))
}

/// Une cada línea de comentario con la siguiente (opción `concatenar_comentarios`): el texto del
/// comentario pasa delante de la descripción de la línea siguiente, que conserva sus importes.
/// Varios comentarios seguidos forman un solo texto; uno al final del documento queda solo.
fn concatenar_comentarios(lineas: Vec<LineaImprimible>) -> Vec<LineaImprimible> {
    let mut resultado = Vec::with_capacity(lineas.len());
    let mut comentario: Option<LineaImprimible> = None;
    for mut linea in lineas {
        if let Some(anterior) = comentario.take() {
            linea.descripcion = [anterior.descripcion.trim(), linea.descripcion.trim()]
                .into_iter()
                .filter(|t| !t.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            if linea.codigo.is_empty() {
                linea.codigo = anterior.codigo;
            }
        }
        if linea.comentario {
            comentario = Some(linea);
        } else {
            resultado.push(linea);
        }
    }
    resultado.extend(comentario);
    resultado
}

/// Prepara los datos de impresión de un documento (función pura, probada aparte).
pub fn imprimible(
    doc: &Documento,
    empresa: &DatosEmpresa,
    ejemplares: &[Ejemplar],
    rectificada: Option<&Documento>,
    opciones: &OpcionesImpresion,
) -> DocumentoImprimible {
    let d = &doc.datos;
    let t = &doc.totales;
    let titulo = match (d.tipo, doc.rectifica.is_some()) {
        (TipoDocumento::Factura, true) => "FACTURA RECTIFICATIVA",
        (TipoDocumento::Factura, false) => "FACTURA",
        (TipoDocumento::Tique, _) => "FACTURA SIMPLIFICADA",
        (TipoDocumento::Albaran, _) => "ALBARÁN",
        (TipoDocumento::Presupuesto, _) => "PRESUPUESTO",
        (TipoDocumento::PedidoProveedor, _) => "PEDIDO",
        (TipoDocumento::Gasto, _) => "FACTURA RECIBIDA",
    };
    let aviso = match (doc.estado, rectificada) {
        (Estado::Anulado, _) => Some(format!("ANULADA: {}", doc.motivo)),
        (_, Some(original)) => Some(format!(
            "Rectifica la factura {} de {}. Motivo: {}",
            original.numero_visible(),
            fecha(original.datos.fecha),
            doc.motivo
        )),
        _ => None,
    };
    let poblacion = |cp: &str, poblacion: &str, provincia: &str| {
        let mut texto = [cp, poblacion].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" ");
        if !provincia.is_empty() && provincia != poblacion {
            texto = format!("{texto} ({provincia})");
        }
        texto
    };
    let lineas: Vec<LineaImprimible> = d
        .lineas
        .iter()
        .zip(&t.importes_linea)
        .map(|(l, importe)| LineaImprimible {
            codigo: l.codigo.clone(),
            descripcion: l.descripcion.clone(),
            comentario: l.comentario,
            cantidad: if l.comentario { String::new() } else { formato_es(l.cantidad.normalize()) },
            precio: if l.comentario { String::new() } else { precio(l.precio) },
            descuento: if l.comentario || l.descuento.is_zero() { String::new() } else { porcentaje(l.descuento) },
            iva: if l.comentario { String::new() } else { porcentaje(l.iva) },
            importe: if l.comentario { String::new() } else { euros(*importe) },
            talla: if opciones.variantes.tallas && !l.comentario { l.talla.clone() } else { String::new() },
            color: if opciones.variantes.colores && !l.comentario { l.color.clone() } else { String::new() },
            lote: if opciones.variantes.lotes && !l.comentario { l.lote.clone() } else { String::new() },
            caducidad: match l.caducidad {
                Some(c) if opciones.variantes.lotes && !l.comentario => fecha(c),
                _ => String::new(),
            },
        })
        .collect();
    let hay = |campo: fn(&LineaImprimible) -> &String| lineas.iter().any(|l| !campo(l).is_empty());
    let (hay_tallas, hay_colores, hay_lotes) = (hay(|l| &l.talla), hay(|l| &l.color), hay(|l| &l.lote) || hay(|l| &l.caducidad));
    let lineas = if opciones.concatenar_comentarios { concatenar_comentarios(lineas) } else { lineas };
    DocumentoImprimible {
        titulo: titulo.into(),
        numero: doc.numero_visible(),
        fecha: fecha(d.fecha),
        fecha_operacion: d.fecha_operacion.filter(|f| *f != d.fecha).map(fecha),
        empresa: EmpresaImprimible {
            nombre: empresa.nombre_facturacion().into(),
            nif: empresa.nif.clone(),
            direccion: empresa.direccion.clone(),
            poblacion: poblacion(&empresa.codigo_postal, &empresa.poblacion, &empresa.provincia),
            telefono: empresa.telefono.clone(),
            email: empresa.email.clone(),
            web: empresa.web.clone(),
            iban: if empresa.iban.is_empty() { String::new() } else { iban::agrupado(&empresa.iban) },
        },
        tercero: TerceroImprimible {
            nombre: d.tercero.nombre.clone(),
            nif: d.tercero.nif.clone(),
            direccion: d.tercero.direccion.clone(),
            poblacion: poblacion(&d.tercero.codigo_postal, &d.tercero.poblacion, &d.tercero.provincia),
        },
        lineas,
        hay_descuentos: d.lineas.iter().any(|l| !l.descuento.is_zero()),
        hay_tallas,
        hay_colores,
        hay_lotes,
        grupos: t
            .grupos
            .iter()
            .map(|g| GrupoImprimible {
                iva: porcentaje(g.iva),
                base: euros(g.base),
                cuota_iva: euros(g.cuota_iva),
                recargo: porcentaje(g.recargo),
                cuota_recargo: euros(g.cuota_recargo),
            })
            .collect(),
        hay_recargo: t.grupos.iter().any(|g| !g.cuota_recargo.is_zero()),
        descuento_general: (!d.condiciones.descuento_general.is_zero()).then(|| porcentaje(d.condiciones.descuento_general)),
        base_imponible: euros(t.base_imponible),
        cuota_iva: euros(t.cuota_iva),
        cuota_recargo: euros(t.cuota_recargo),
        retencion: (!t.retencion.is_zero())
            .then(|| format!("Retención IRPF {}: -{}", porcentaje(d.condiciones.retencion), euros(t.retencion))),
        total: euros(t.total),
        forma_pago: d.forma_pago.as_ref().map(|f| f.nombre.clone()),
        plazos: if d.plazos.len() > 1 || d.forma_pago.is_some() {
            d.plazos
                .iter()
                .map(|p| PlazoImprimible { vencimiento: fecha(p.vencimiento), importe: euros(p.importe), pagado: p.pagado })
                .collect()
        } else {
            Vec::new()
        },
        notas: d.notas.clone(),
        aviso,
        ejemplares: ejemplares.iter().map(|e| e.texto_con(opciones).to_string()).collect(),
        qr: None,
    }
}

/// Casos de uso de impresión.
#[derive(Clone)]
pub struct ServicioImpresion {
    documentos: Arc<dyn RepositorioDocumentos>,
    empresa: Arc<dyn RepositorioEmpresa>,
    repositorio: Arc<dyn RepositorioImpresion>,
    verifactu: Arc<dyn RepositorioVerifactu>,
    configuracion: Arc<dyn RepositorioConfiguracion>,
    variantes: Arc<dyn RepositorioVariantes>,
    maquetador: Arc<dyn Maquetador>,
}

impl ServicioImpresion {
    pub fn new(
        documentos: Arc<dyn RepositorioDocumentos>,
        empresa: Arc<dyn RepositorioEmpresa>,
        repositorio: Arc<dyn RepositorioImpresion>,
        verifactu: Arc<dyn RepositorioVerifactu>,
        configuracion: Arc<dyn RepositorioConfiguracion>,
        variantes: Arc<dyn RepositorioVariantes>,
    ) -> Self {
        Self { documentos, empresa, repositorio, verifactu, configuracion, variantes, maquetador: Arc::new(SinMaquetador) }
    }

    pub fn con_maquetador(self, maquetador: Arc<dyn Maquetador>) -> Self {
        Self { maquetador, ..self }
    }

    /// Datos que se enviarían a la plantilla (para depurar plantillas por MCP).
    pub fn datos(&self, id: i64, copias: u32) -> Result<DocumentoImprimible, ErrorApp> {
        let doc = self.documento(id)?;
        let ejemplares = impresion::ejemplares(copias, self.repositorio.impresiones(id)?);
        self.preparar(&doc, &ejemplares)
    }

    /// PDF del documento con `copias` ejemplares; anota la impresión (las siguientes serán duplicados).
    pub fn documento_pdf(&self, id: i64, copias: u32) -> Result<Vec<u8>, ErrorApp> {
        let doc = self.documento(id)?;
        let ejemplares = impresion::ejemplares(copias, self.repositorio.impresiones(id)?);
        let datos = self.preparar(&doc, &ejemplares)?;
        let pdf = self.maquetador.documento(&self.plantilla(doc.datos.tipo)?, &datos).map_err(error_impresion)?;
        if doc.estado != Estado::Borrador {
            self.repositorio.anotar_impresion(id)?;
        }
        Ok(pdf)
    }

    /// Plantilla en uso para un tipo (personalizada o, si no hay, la incorporada).
    pub fn plantilla(&self, tipo: TipoDocumento) -> Result<String, ErrorApp> {
        Ok(self.repositorio.plantilla(tipo)?.unwrap_or_else(|| self.maquetador.plantilla_por_defecto(tipo).to_string()))
    }

    /// Guarda una plantilla personalizada tras comprobar que genera un PDF con un documento de
    /// ejemplo (con talla, color y lote, para probar también esas columnas).
    pub fn guardar_plantilla(&self, tipo: TipoDocumento, contenido: &str) -> Result<(), ErrorApp> {
        let ejemplo = DocumentoImprimible::ejemplo_con(tipo, VariantesImpresion { tallas: true, colores: true, lotes: true });
        self.maquetador.documento(contenido, &ejemplo).map_err(|e| ErrorApp::Validacion {
            errores: vec![factora_core::validacion::ErrorCampo { campo: "plantilla", mensaje: e }],
        })?;
        Ok(self.repositorio.guardar_plantilla(tipo, contenido)?)
    }

    /// PDF de prueba de una plantilla sin guardarla: con los datos del documento `id` (sin anotar
    /// la impresión) o, si no se indica, con el documento de ejemplo del tipo.
    pub fn vista_previa(&self, tipo: TipoDocumento, contenido: &str, id: Option<i64>) -> Result<Vec<u8>, ErrorApp> {
        let datos = match id {
            Some(id) => self.preparar(&self.documento(id)?, &[Ejemplar::Original])?,
            None => DocumentoImprimible::ejemplo_con(tipo, self.variantes_en_uso()?),
        };
        self.maquetador.documento(contenido, &datos).map_err(|e| ErrorApp::Validacion {
            errores: vec![factora_core::validacion::ErrorCampo { campo: "plantilla", mensaje: e }],
        })
    }

    pub fn restablecer_plantilla(&self, tipo: TipoDocumento) -> Result<(), ErrorApp> {
        Ok(self.repositorio.borrar_plantilla(tipo)?)
    }

    /// PDF de un listado o estadística.
    pub fn informe_pdf(&self, informe: &Informe) -> Result<Vec<u8>, ErrorApp> {
        let empresa = self.empresa.obtener_empresa()?.ok_or(ErrorApp::NoEncontrado { entidad: "empresa", id: 0 })?;
        self.maquetador.informe(empresa.nombre_facturacion(), informe).map_err(error_impresion)
    }

    fn documento(&self, id: i64) -> Result<Documento, ErrorApp> {
        self.documentos.obtener_documento(id)?.ok_or(ErrorApp::NoEncontrado { entidad: "documento", id })
    }

    /// Tallas, colores y lotes que usa la empresa.
    fn variantes_en_uso(&self) -> Result<VariantesImpresion, ErrorApp> {
        Ok(VariantesImpresion::from(&self.variantes.obtener_configuracion_variantes()?.unwrap_or_default()))
    }

    fn preparar(&self, doc: &Documento, ejemplares: &[Ejemplar]) -> Result<DocumentoImprimible, ErrorApp> {
        let empresa = self.empresa.obtener_empresa()?.ok_or(ErrorApp::NoEncontrado { entidad: "empresa", id: 0 })?;
        let rectificada = doc.rectifica.map(|id| self.documento(id)).transpose()?;
        let mut opciones = OpcionesImpresion::from(&self.configuracion.obtener_configuracion()?.unwrap_or_default());
        opciones.variantes = self.variantes_en_uso()?;
        let mut datos = imprimible(doc, &empresa, ejemplares, rectificada.as_ref(), &opciones);
        datos.qr = self.verifactu.registro_alta(doc.id)?.map(|r| factora_core::verifactu::url_qr(&r, true));
        Ok(datos)
    }
}

fn error_impresion(mensaje: String) -> ErrorApp {
    ErrorApp::NoPermitido { mensaje: format!("no se pudo generar el PDF: {mensaje}") }
}

impl DocumentoImprimible {
    /// Documento de ejemplo para validar plantillas.
    pub fn ejemplo(tipo: TipoDocumento) -> Self {
        Self::ejemplo_con(tipo, VariantesImpresion::default())
    }

    /// Documento de ejemplo cuya línea lleva talla, color y lote si la empresa los usa.
    pub fn ejemplo_con(tipo: TipoDocumento, variantes: VariantesImpresion) -> Self {
        use chrono::NaiveDate;
        use factora_core::calculo::{Condiciones, RecargoVigente, calcular};
        use factora_core::documento::{DatosDocumento, Linea, Tercero};
        use rust_decimal::Decimal;

        let mut datos = DatosDocumento::nuevo(tipo, NaiveDate::from_ymd_opt(2026, 1, 15).unwrap_or_default());
        datos.tercero = Tercero { nombre: "Cliente de ejemplo".into(), nif: "75546719E".into(), ..Default::default() };
        datos.lineas = vec![Linea {
            codigo: "EJ1".into(),
            descripcion: "Artículo de ejemplo".into(),
            cantidad: Decimal::from(2),
            precio: Decimal::from(10),
            iva: Decimal::from(21),
            talla: "M".into(),
            color: "Azul".into(),
            lote: "AA-0001".into(),
            caducidad: NaiveDate::from_ymd_opt(2026, 12, 31),
            ..Default::default()
        }];
        let totales = calcular(&datos.lineas_calculo(), &Condiciones::default(), &RecargoVigente);
        let doc = Documento {
            id: 0,
            ejercicio: 2026,
            numero: Some(1),
            estado: Estado::Emitido,
            pendiente: totales.total,
            totales,
            datos,
            origenes: Vec::new(),
            destino: None,
            rectifica: None,
            motivo: String::new(),
        };
        let empresa = DatosEmpresa { nombre: "Empresa de ejemplo".into(), nif: "12345671F".into(), ..Default::default() };
        imprimible(&doc, &empresa, &[Ejemplar::Original], None, &OpcionesImpresion { variantes, ..Default::default() })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use chrono::NaiveDate;
    use factora_core::calculo::{Condiciones, RecargoVigente, calcular};
    use factora_core::documento::{DatosDocumento, Linea, Tercero};
    use factora_core::plazos::FormaPago;
    use rust_decimal_macros::dec;

    use super::*;

    fn factura() -> Documento {
        let mut datos = DatosDocumento::nuevo(TipoDocumento::Factura, NaiveDate::from_ymd_opt(2026, 10, 20).unwrap());
        datos.tercero = Tercero {
            nombre: "Cliente 1".into(),
            nif: "75546719E".into(),
            codigo_postal: "21240".into(),
            poblacion: "Aroche".into(),
            provincia: "Huelva".into(),
            ..Default::default()
        };
        datos.condiciones = Condiciones { retencion: dec!(15), descuento_general: dec!(5), ..Default::default() };
        datos.lineas = vec![
            Linea::comentario("Obra calle Mayor"),
            Linea { descripcion: "Tornillo".into(), cantidad: dec!(1500), precio: dec!(0.155), descuento: dec!(3), iva: dec!(21), ..Default::default() },
        ];
        datos.forma_pago = Some(FormaPago::a_meses("30/60 días", &[1, 2]));
        let totales = calcular(&datos.lineas_calculo(), &datos.condiciones, &RecargoVigente);
        datos.plazos = factora_core::plazos::generar(totales.total, datos.fecha, datos.forma_pago.as_ref().unwrap());
        Documento {
            id: 1,
            ejercicio: 2026,
            numero: Some(7),
            estado: Estado::Emitido,
            pendiente: totales.total,
            totales,
            datos,
            origenes: vec![],
            destino: None,
            rectifica: None,
            motivo: String::new(),
        }
    }

    fn empresa() -> DatosEmpresa {
        DatosEmpresa {
            nombre: "ACME".into(),
            nif: "12345671F".into(),
            iban: "ES9121000418450200051332".into(),
            codigo_postal: "21240".into(),
            poblacion: "Aroche".into(),
            provincia: "Huelva".into(),
            ..Default::default()
        }
    }

    #[test]
    fn formatea_en_espanol_para_la_plantilla() {
        let sin_concatenar = OpcionesImpresion { concatenar_comentarios: false, ..Default::default() };
        let d = imprimible(&factura(), &empresa(), &[Ejemplar::Original, Ejemplar::Copia], None, &sin_concatenar);
        assert_eq!((d.titulo.as_str(), d.numero.as_str(), d.fecha.as_str()), ("FACTURA", "2600007", "20/10/2026"));
        assert_eq!(d.empresa.iban, "ES91 2100 0418 4502 0005 1332");
        assert_eq!(d.tercero.poblacion, "21240 Aroche (Huelva)");
        assert_eq!(d.lineas[0].importe, "", "los comentarios no llevan importe");
        let l = &d.lineas[1];
        assert_eq!((l.cantidad.as_str(), l.precio.as_str(), l.descuento.as_str(), l.importe.as_str()), ("1.500", "0,155", "3 %", "225,53 €"));
        assert_eq!(d.descuento_general.as_deref(), Some("5 %"));
        assert_eq!(d.grupos[0].iva, "21 %");
        assert_eq!(d.retencion.as_deref(), Some("Retención IRPF 15 %: -32,14 €"));
        assert_eq!(d.plazos.len(), 2);
        assert_eq!(d.ejemplares, ["ORIGINAL", "COPIA"]);
    }

    #[test]
    fn rectificativa_y_anulada_llevan_aviso() {
        let original = factura();
        let mut r = factura();
        r.rectifica = Some(1);
        r.motivo = "Devolución".into();
        let d = imprimible(&r, &empresa(), &[Ejemplar::Original], Some(&original), &OpcionesImpresion::default());
        assert_eq!(d.titulo, "FACTURA RECTIFICATIVA");
        assert_eq!(d.aviso.as_deref(), Some("Rectifica la factura 2600007 de 20/10/2026. Motivo: Devolución"));
        let mut anulada = factura();
        anulada.estado = Estado::Anulado;
        anulada.motivo = "Error".into();
        assert_eq!(imprimible(&anulada, &empresa(), &[], None, &OpcionesImpresion::default()).aviso.as_deref(), Some("ANULADA: Error"));
    }

    #[test]
    fn concatena_cada_comentario_con_la_linea_siguiente() {
        let mut doc = factura();
        doc.datos.lineas.insert(1, Linea::comentario("Fase 1:"));
        doc.datos.lineas.push(Linea::comentario("Gracias por su confianza"));
        doc.totales = calcular(&doc.datos.lineas_calculo(), &doc.datos.condiciones, &RecargoVigente);
        let d = imprimible(&doc, &empresa(), &[Ejemplar::Original], None, &OpcionesImpresion::default());
        let lineas: Vec<_> = d.lineas.iter().map(|l| (l.descripcion.as_str(), l.comentario, l.importe.as_str())).collect();
        assert_eq!(lineas, [("Obra calle Mayor Fase 1: Tornillo", false, "225,53 €"), ("Gracias por su confianza", true, "")]);
        let sin = OpcionesImpresion { concatenar_comentarios: false, ..Default::default() };
        assert_eq!(imprimible(&doc, &empresa(), &[Ejemplar::Original], None, &sin).lineas.len(), 4);
    }

    #[test]
    fn textos_de_copia_y_duplicado_de_la_configuracion() {
        let (app, id) = app_con_factura();
        let c = factora_core::configuracion::Configuracion { texto_copia: "Copia cliente".into(), texto_duplicado: "Reimpresión".into(), ..Default::default() };
        app.configuracion.actualizar(c).unwrap();
        assert_eq!(app.impresion.documento_pdf(id, 2).unwrap(), b"por defecto:ORIGINAL,Copia cliente");
        assert_eq!(app.impresion.datos(id, 1).unwrap().ejemplares, ["Reimpresión"]);
    }

    #[test]
    fn talla_color_y_lote_solo_si_la_empresa_los_usa() {
        let mut doc = factura();
        doc.datos.lineas[0].talla = "XL".into();
        doc.datos.lineas[1].talla = "40".into();
        doc.datos.lineas[1].color = "Granate".into();
        doc.datos.lineas[1].lote = "AA-0003".into();
        doc.datos.lineas[1].caducidad = NaiveDate::from_ymd_opt(2027, 3, 1);
        let sin = imprimible(&doc, &empresa(), &[Ejemplar::Original], None, &OpcionesImpresion { concatenar_comentarios: false, ..Default::default() });
        assert!(!sin.hay_tallas && !sin.hay_colores && !sin.hay_lotes);
        assert!(sin.lineas.iter().all(|l| l.talla.is_empty() && l.color.is_empty() && l.lote.is_empty() && l.caducidad.is_empty()));

        let opciones = OpcionesImpresion {
            concatenar_comentarios: false,
            variantes: VariantesImpresion { tallas: true, colores: false, lotes: true },
            ..Default::default()
        };
        let d = imprimible(&doc, &empresa(), &[Ejemplar::Original], None, &opciones);
        assert!(d.hay_tallas && !d.hay_colores && d.hay_lotes);
        assert_eq!(d.lineas[0].talla, "", "los comentarios no llevan talla");
        let l = &d.lineas[1];
        assert_eq!((l.talla.as_str(), l.color.as_str(), l.lote.as_str(), l.caducidad.as_str()), ("40", "", "AA-0003", "01/03/2027"));
        let ejemplo = DocumentoImprimible::ejemplo_con(TipoDocumento::Albaran, VariantesImpresion { tallas: false, colores: true, lotes: false });
        assert!(!ejemplo.hay_tallas && ejemplo.hay_colores && ejemplo.lineas[0].lote.is_empty());
    }

    #[test]
    fn imprime_las_tallas_si_la_empresa_las_usa() {
        use crate::pruebas::RepositoriosEnMemoria;
        let repos = Arc::new(RepositoriosEnMemoria::default());
        repos.guardar_empresa(&DatosEmpresa { codigo: "00001".into(), ejercicio: 2026, ..empresa() }).unwrap();
        let mut doc = factura();
        doc.id = 0;
        doc.datos.lineas[1].talla = "40".into();
        let mut lote = [doc];
        repos.guardar_documentos(&mut lote).unwrap();
        let app = crate::Aplicacion::new(repos).con_maquetador(Arc::new(MaquetadorFalso));
        let id = lote[0].id;
        assert!(!app.impresion.datos(id, 1).unwrap().hay_tallas, "la empresa no usa tallas");
        app.variantes.activar(true, false, false).unwrap();
        let d = app.impresion.datos(id, 1).unwrap();
        assert!(d.hay_tallas && !d.hay_lotes);
        assert!(d.lineas.iter().any(|l| l.talla == "40"));
        assert_eq!(app.impresion.variantes_en_uso().unwrap(), VariantesImpresion { tallas: true, colores: false, lotes: false });
    }

    #[test]
    fn el_ejemplo_es_coherente() {
        let e = DocumentoImprimible::ejemplo(TipoDocumento::Albaran);
        assert_eq!((e.titulo.as_str(), e.total.as_str()), ("ALBARÁN", "24,20 €"));
    }

    /// Maquetador falso: devuelve como "PDF" los ejemplares, y falla con plantillas que digan "mal".
    pub(crate) struct MaquetadorFalso;

    impl Maquetador for MaquetadorFalso {
        fn plantilla_por_defecto(&self, _: TipoDocumento) -> &'static str {
            "por defecto"
        }
        fn documento(&self, plantilla: &str, datos: &DocumentoImprimible) -> Result<Vec<u8>, String> {
            if plantilla.contains("mal") {
                return Err("error de sintaxis".into());
            }
            Ok(format!("{plantilla}:{}", datos.ejemplares.join(",")).into_bytes())
        }
        fn informe(&self, empresa: &str, informe: &Informe) -> Result<Vec<u8>, String> {
            Ok(format!("{empresa}:{}", informe.titulo).into_bytes())
        }
        fn recibos(&self, datos: &RecibosImprimibles) -> Result<Vec<u8>, String> {
            Ok(format!("recibos:{}", datos.recibos.len()).into_bytes())
        }
        fn etiquetas(&self, datos: &EtiquetasImprimibles) -> Result<Vec<u8>, String> {
            Ok(format!("etiquetas:{}:{}", datos.tipo, datos.hojas.len()).into_bytes())
        }
    }

    fn app_con_factura() -> (crate::Aplicacion, i64) {
        use crate::pruebas::RepositoriosEnMemoria;
        let repos = Arc::new(RepositoriosEnMemoria::default());
        repos.guardar_empresa(&DatosEmpresa { codigo: "00001".into(), ejercicio: 2026, ..empresa() }).unwrap();
        let mut lote = [Documento { id: 0, ..factura() }];
        repos.guardar_documentos(&mut lote).unwrap();
        (crate::Aplicacion::new(repos).con_maquetador(Arc::new(MaquetadorFalso)), lote[0].id)
    }

    #[test]
    fn primera_impresion_original_y_despues_duplicados() {
        let (app, id) = app_con_factura();
        assert_eq!(app.impresion.documento_pdf(id, 2).unwrap(), b"por defecto:ORIGINAL,COPIA");
        assert_eq!(app.impresion.documento_pdf(id, 1).unwrap(), b"por defecto:DUPLICADO");
        assert_eq!(app.impresion.datos(id, 1).unwrap().ejemplares, ["DUPLICADO"]);
    }

    #[test]
    fn plantillas_personalizadas_validadas() {
        let (app, id) = app_con_factura();
        assert!(matches!(app.impresion.guardar_plantilla(TipoDocumento::Factura, "mal"), Err(ErrorApp::Validacion { .. })));
        app.impresion.guardar_plantilla(TipoDocumento::Factura, "mía").unwrap();
        assert_eq!(app.impresion.plantilla(TipoDocumento::Factura).unwrap(), "mía");
        assert!(app.impresion.documento_pdf(id, 1).unwrap().starts_with(b"m\xc3\xada:"));
        app.impresion.restablecer_plantilla(TipoDocumento::Factura).unwrap();
        assert_eq!(app.impresion.plantilla(TipoDocumento::Factura).unwrap(), "por defecto");
    }

    #[test]
    fn vista_previa_sin_guardar_ni_anotar() {
        let (app, id) = app_con_factura();
        assert_eq!(app.impresion.vista_previa(TipoDocumento::Albaran, "prueba", None).unwrap(), b"prueba:ORIGINAL");
        assert_eq!(app.impresion.vista_previa(TipoDocumento::Factura, "prueba", Some(id)).unwrap(), b"prueba:ORIGINAL");
        assert_eq!(app.impresion.vista_previa(TipoDocumento::Factura, "prueba", Some(id)).unwrap(), b"prueba:ORIGINAL", "no cuenta como impresión");
        assert_eq!(app.impresion.plantilla(TipoDocumento::Factura).unwrap(), "por defecto", "no se guarda");
        assert!(matches!(app.impresion.vista_previa(TipoDocumento::Factura, "mal", None), Err(ErrorApp::Validacion { .. })));
        assert!(matches!(app.impresion.vista_previa(TipoDocumento::Factura, "prueba", Some(999)), Err(ErrorApp::NoEncontrado { .. })));
    }

    #[test]
    fn sin_maquetador_la_impresion_no_esta_disponible() {
        let (app, id) = app_con_factura();
        let sin = crate::Aplicacion { impresion: ServicioImpresion { maquetador: Arc::new(SinMaquetador), ..app.impresion.clone() }, ..app };
        assert!(matches!(sin.impresion.documento_pdf(id, 1), Err(ErrorApp::NoPermitido { .. })));
    }
}
