//! Documentos comerciales: presupuestos, albaranes, facturas, tiques, gastos y pedidos a proveedor.
//!
//! Un único modelo para todos los tipos (como el `CONTENI` común de FactuCont), con las reglas de
//! cada tipo en métodos de [`TipoDocumento`]. Diferencias intencionadas con FactuCont:
//! - El tercero se referencia por `id` y se guarda una copia de sus datos fiscales.
//! - Serie y ejercicio son campos propios; el número es entero y se formatea al mostrarlo.
//! - Una factura emitida no se modifica ni se borra: se corrige con una rectificativa (serie R)
//!   o se anula. Los documentos convertidos guardan su origen.

use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::calculo::{Condiciones, LineaCalculo, Totales};
use crate::plazos::{FormaPago, Plazo};
use crate::validacion::{ErroresValidacion, Validador, recortar};

/// Serie reservada para las facturas rectificativas (como en FactuCont).
pub const SERIE_RECTIFICATIVAS: &str = "R";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum TipoDocumento {
    Presupuesto,
    Albaran,
    Factura,
    /// Venta en mostrador (factura simplificada).
    Tique,
    /// Factura recibida de un proveedor.
    Gasto,
    PedidoProveedor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum Lado {
    Venta,
    Compra,
}

impl TipoDocumento {
    pub const TODOS: [Self; 6] =
        [Self::Presupuesto, Self::Albaran, Self::Factura, Self::Tique, Self::Gasto, Self::PedidoProveedor];

    pub fn lado(self) -> Lado {
        match self {
            Self::Gasto | Self::PedidoProveedor => Lado::Compra,
            _ => Lado::Venta,
        }
    }

    /// Letra con la que FactuCont identifica el tipo en sus ficheros (`CONTENI.RFALIN`).
    pub fn letra(self) -> char {
        match self {
            Self::Presupuesto => 'P',
            Self::Albaran => 'A',
            Self::Factura => 'F',
            Self::Tique => 'M',
            Self::Gasto => 'G',
            Self::PedidoProveedor => 'D',
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Presupuesto => "presupuesto",
            Self::Albaran => "albarán",
            Self::Factura => "factura",
            Self::Tique => "tique",
            Self::Gasto => "gasto",
            Self::PedidoProveedor => "pedido a proveedor",
        }
    }

    /// Documentos con valor fiscal: una vez emitidos no se modifican.
    pub fn es_fiscal(self) -> bool {
        matches!(self, Self::Factura | Self::Tique)
    }

    /// Requiere tercero identificado (el tique puede ser a un cliente anónimo).
    pub fn exige_tercero(self) -> bool {
        !matches!(self, Self::Tique)
    }

    /// Lleva control de cobros o pagos (los presupuestos y pedidos a proveedor no).
    pub fn tiene_cobros(self) -> bool {
        !matches!(self, Self::Presupuesto | Self::PedidoProveedor)
    }

    /// Tipos a los que se puede convertir este (Operaciones de FactuCont).
    pub fn conversiones(self) -> &'static [Self] {
        match self {
            Self::Presupuesto => &[Self::Albaran, Self::Factura],
            Self::Albaran | Self::Tique => &[Self::Factura],
            Self::PedidoProveedor => &[Self::Gasto],
            Self::Factura | Self::Gasto => &[],
        }
    }
}

/// Estado del documento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum Estado {
    /// En preparación: sin número (solo facturas y tiques) y modificable.
    Borrador,
    /// Emitido con número. Facturas y tiques ya no se pueden modificar.
    #[default]
    Emitido,
    /// Factura o tique anulado: conserva su número pero no cuenta en ventas ni impuestos.
    Anulado,
}

/// Datos del cliente o proveedor tal como figuran en el documento.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Tercero {
    /// Cliente (ventas) o proveedor (compras); `None` en tiques anónimos.
    pub id: Option<i64>,
    pub nombre: String,
    pub nif: String,
    pub direccion: String,
    pub codigo_postal: String,
    pub poblacion: String,
    pub provincia: String,
    pub pais: String,
}

/// Línea de un documento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Linea {
    pub articulo_id: Option<i64>,
    pub codigo: String,
    pub descripcion: String,
    pub cantidad: Decimal,
    pub precio: Decimal,
    /// Descuento de la línea en %.
    pub descuento: Decimal,
    /// Tipo de IVA en %.
    pub iva: Decimal,
    /// Línea de solo texto (sin importe).
    pub comentario: bool,
    /// La línea mueve existencias (falso en las copiadas de un albarán al facturarlo).
    pub mueve_stock: bool,
    /// Talla (empresas con tallas; vacía = genérica).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub talla: String,
    /// Color (empresas con colores; vacío = genérico).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub color: String,
    /// Lote (empresas con trazabilidad): las compras dan entrada al lote y las ventas lo consumen.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub lote: String,
    /// Caducidad del lote (la escribe la compra que da entrada al lote).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caducidad: Option<NaiveDate>,
}

impl Default for Linea {
    fn default() -> Self {
        Self {
            articulo_id: None,
            codigo: String::new(),
            descripcion: String::new(),
            cantidad: Decimal::ONE,
            precio: Decimal::ZERO,
            descuento: Decimal::ZERO,
            iva: Decimal::ZERO,
            comentario: false,
            mueve_stock: true,
            talla: String::new(),
            color: String::new(),
            lote: String::new(),
            caducidad: None,
        }
    }
}

impl Linea {
    pub fn comentario(texto: impl Into<String>) -> Self {
        Self { descripcion: texto.into(), cantidad: Decimal::ZERO, comentario: true, mueve_stock: false, ..Default::default() }
    }

    pub fn calculo(&self) -> LineaCalculo {
        LineaCalculo {
            cantidad: self.cantidad,
            precio: self.precio,
            descuento: self.descuento,
            iva: self.iva,
            comentario: self.comentario,
        }
    }
}

/// Datos editables de un documento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DatosDocumento {
    pub tipo: TipoDocumento,
    /// Serie; vacía = serie general.
    #[serde(default)]
    pub serie: String,
    pub fecha: NaiveDate,
    /// Fecha de la operación si difiere de la de expedición.
    #[serde(default)]
    pub fecha_operacion: Option<NaiveDate>,
    #[serde(default)]
    pub tercero: Tercero,
    #[serde(default)]
    pub condiciones: Condiciones,
    #[serde(default)]
    pub lineas: Vec<Linea>,
    #[serde(default)]
    pub forma_pago: Option<FormaPago>,
    /// Si va vacío se generan a partir de la forma de pago (o un único plazo al contado).
    #[serde(default)]
    pub plazos: Vec<Plazo>,
    #[serde(default)]
    pub agente_id: Option<i64>,
    /// % de comisión del agente sobre la base imponible.
    #[serde(default)]
    pub comision: Decimal,
    #[serde(default)]
    pub notas: String,
    /// Gastos: número de la factura del proveedor.
    #[serde(default)]
    pub referencia_externa: String,
    /// Gastos: posición del epígrafe en `DatosEmpresa::epigrafes_gasto`.
    #[serde(default)]
    pub epigrafe: Option<usize>,
    /// Gastos: el IVA soportado es deducible.
    #[serde(default = "verdadero")]
    pub deducible: bool,
    /// Pedidos a proveedor: mercancía recibida (entonces mueve existencias).
    #[serde(default)]
    pub recibido: bool,
}

fn verdadero() -> bool {
    true
}

impl DatosDocumento {
    pub fn nuevo(tipo: TipoDocumento, fecha: NaiveDate) -> Self {
        Self {
            tipo,
            serie: String::new(),
            fecha,
            fecha_operacion: None,
            tercero: Tercero::default(),
            condiciones: Condiciones::default(),
            lineas: Vec::new(),
            forma_pago: None,
            plazos: Vec::new(),
            agente_id: None,
            comision: Decimal::ZERO,
            notas: String::new(),
            referencia_externa: String::new(),
            epigrafe: None,
            deducible: true,
            recibido: false,
        }
    }

    /// Normaliza y valida. `para_emitir` exige lo necesario para un documento definitivo.
    pub fn validar(mut self, para_emitir: bool) -> Result<Self, ErroresValidacion> {
        self.serie = self.serie.trim().to_uppercase();
        recortar(&mut [
            &mut self.tercero.nombre,
            &mut self.tercero.nif,
            &mut self.tercero.direccion,
            &mut self.tercero.codigo_postal,
            &mut self.tercero.poblacion,
            &mut self.tercero.provincia,
            &mut self.referencia_externa,
        ]);
        self.tercero.nif = self.tercero.nif.to_uppercase();
        if self.tercero.pais.trim().is_empty() {
            self.tercero.pais = "ES".into();
        }
        for linea in &mut self.lineas {
            linea.codigo = linea.codigo.trim().to_string();
            recortar(&mut [&mut linea.talla, &mut linea.color, &mut linea.lote]);
            if linea.comentario {
                linea.mueve_stock = false;
                // Un comentario no lleva talla, color ni lote.
                linea.talla.clear();
                linea.color.clear();
                linea.lote.clear();
                linea.caducidad = None;
            }
        }

        let mut v = Validador::default();
        v.exigir(self.serie.len() <= 3 && self.serie.chars().all(|c| c.is_ascii_alphanumeric()), "serie", "hasta 3 letras o números");
        if para_emitir && self.tipo.exige_tercero() {
            v.obligatorio(&self.tercero.nombre, "tercero");
        }
        if para_emitir && self.tipo == TipoDocumento::Factura {
            v.obligatorio(&self.tercero.nif, "tercero.nif");
        }
        if para_emitir {
            v.exigir(self.lineas.iter().any(|l| !l.comentario), "lineas", "el documento no tiene ninguna línea");
        }
        for linea in self.lineas.iter().filter(|l| !l.comentario) {
            v.exigir(!linea.descripcion.trim().is_empty() || !linea.codigo.is_empty(), "lineas", "hay líneas sin descripción");
            v.exigir(
                (Decimal::ZERO..=Decimal::ONE_HUNDRED).contains(&linea.descuento),
                "lineas",
                "el descuento de línea debe estar entre 0 y 100",
            );
            v.exigir((Decimal::ZERO..Decimal::ONE_HUNDRED).contains(&linea.iva), "lineas", "tipo de IVA no válido");
        }
        let c = &self.condiciones;
        v.exigir((Decimal::ZERO..=Decimal::ONE_HUNDRED).contains(&c.descuento_general), "descuento_general", "debe estar entre 0 y 100");
        v.exigir((Decimal::ZERO..Decimal::ONE_HUNDRED).contains(&c.retencion), "retencion", "debe estar entre 0 y 100");
        v.exigir(!(c.exento && c.recargo_equivalencia), "recargo_equivalencia", "un documento exento no lleva recargo");
        v.exigir(self.fecha_operacion.is_none_or(|f| f <= self.fecha), "fecha_operacion", "no puede ser posterior a la fecha del documento");
        if self.tipo == TipoDocumento::Gasto && para_emitir {
            v.obligatorio(&self.referencia_externa, "referencia_externa");
        }
        v.resultado(self)
    }

    pub fn ejercicio(&self) -> i32 {
        self.fecha.year()
    }

    pub fn lineas_calculo(&self) -> Vec<LineaCalculo> {
        self.lineas.iter().map(Linea::calculo).collect()
    }
}

/// Documento guardado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Documento {
    pub id: i64,
    pub ejercicio: i32,
    /// Número dentro de (tipo, serie, ejercicio); `None` en borradores de factura o tique.
    pub numero: Option<u32>,
    pub estado: Estado,
    #[serde(flatten)]
    pub datos: DatosDocumento,
    pub totales: Totales,
    /// Importe pendiente de cobro o pago (plazos no pagados).
    pub pendiente: Decimal,
    /// Documentos de los que procede (albaranes facturados, presupuesto aceptado…).
    pub origenes: Vec<i64>,
    /// Documento en el que se ha convertido (p. ej. la factura de un albarán).
    pub destino: Option<i64>,
    /// Factura rectificada por esta (solo rectificativas).
    pub rectifica: Option<i64>,
    pub motivo: String,
}

impl Documento {
    /// Número para mostrar: `[SERIE/]AANNNNN`, como FactuCont (`2600001`, `B/2600001`).
    pub fn numero_visible(&self) -> String {
        numero_visible(&self.datos.serie, self.ejercicio, self.numero)
    }

    /// Se pueden cambiar líneas, tercero, fechas y condiciones.
    pub fn modificable(&self) -> Result<(), String> {
        match (self.estado, self.datos.tipo.es_fiscal()) {
            (Estado::Anulado, _) => Err(format!("{} anulado", self.datos.tipo.nombre())),
            (Estado::Emitido, true) => Err(format!(
                "la {} {} ya está emitida: corrígela con una rectificativa",
                self.datos.tipo.nombre(),
                self.numero_visible()
            )),
            _ if self.destino.is_some() => Err(format!(
                "el {} {} ya se ha convertido en otro documento",
                self.datos.tipo.nombre(),
                self.numero_visible()
            )),
            _ => Ok(()),
        }
    }

    /// Operaciones permitidas sobre el documento en su estado actual (para habilitar la interfaz).
    pub fn acciones(&self) -> Acciones {
        let emitido = self.estado == Estado::Emitido;
        Acciones {
            bloqueo_modificar: self.modificable().err(),
            bloqueo_borrar: self.borrable().err(),
            emitir: self.estado == Estado::Borrador,
            anular: emitido && self.datos.tipo.es_fiscal(),
            rectificar: emitido && self.datos.tipo == TipoDocumento::Factura,
            convertir_a: if emitido && self.destino.is_none() { self.datos.tipo.conversiones().to_vec() } else { Vec::new() },
            marcar_plazos: self.estado != Estado::Anulado,
            recibir: self.datos.tipo == TipoDocumento::PedidoProveedor && self.modificable().is_ok(),
        }
    }

    /// Se puede borrar: no emitido si es fiscal y no convertido.
    pub fn borrable(&self) -> Result<(), String> {
        if self.datos.tipo.es_fiscal() && self.estado != Estado::Borrador {
            return Err(format!("no se puede borrar la {} {}: anúlala o rectifícala", self.datos.tipo.nombre(), self.numero_visible()));
        }
        if self.destino.is_some() {
            return Err(format!("el {} {} ya se ha convertido en otro documento", self.datos.tipo.nombre(), self.numero_visible()));
        }
        Ok(())
    }

    /// Signo con el que las líneas que mueven existencias afectan al almacén: −1 salida, +1 entrada.
    pub fn signo_stock(&self) -> i8 {
        if self.estado != Estado::Emitido {
            return 0;
        }
        match self.datos.tipo {
            TipoDocumento::Albaran | TipoDocumento::Factura | TipoDocumento::Tique => -1,
            TipoDocumento::Gasto => 1,
            TipoDocumento::PedidoProveedor if self.datos.recibido => 1,
            TipoDocumento::Presupuesto | TipoDocumento::PedidoProveedor => 0,
        }
    }

    /// Movimientos de almacén (artículo, cantidad con signo) que produce el documento.
    pub fn movimientos_stock(&self) -> Vec<(i64, Decimal)> {
        let signo = Decimal::from(self.signo_stock());
        if signo.is_zero() {
            return Vec::new();
        }
        self.datos
            .lineas
            .iter()
            .filter(|l| l.mueve_stock && !l.comentario)
            .filter_map(|l| Some((l.articulo_id?, l.cantidad * signo)))
            .collect()
    }

    /// Cuenta para ventas, compras e impuestos.
    pub fn computable(&self) -> bool {
        self.estado == Estado::Emitido
    }
}

/// Qué se puede hacer con un documento. Los bloqueos llevan el motivo para mostrarlo al usuario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Acciones {
    /// `None` si se pueden cambiar sus datos; si no, el motivo.
    pub bloqueo_modificar: Option<String>,
    /// `None` si se puede borrar; si no, el motivo.
    pub bloqueo_borrar: Option<String>,
    /// Es un borrador que se puede emitir.
    pub emitir: bool,
    pub anular: bool,
    pub rectificar: bool,
    /// Tipos en los que se puede convertir ahora (vacío si ya está convertido).
    pub convertir_a: Vec<TipoDocumento>,
    /// Se pueden marcar plazos como cobrados o pagados.
    pub marcar_plazos: bool,
    /// Pedido a proveedor que se puede marcar como recibido.
    pub recibir: bool,
}

/// Situación de un documento en las listas (derivada, no se guarda): el estado combinado con
/// los cobros, los vencimientos y las rectificativas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum Situacion {
    Borrador,
    /// Emitido sin cobros que controlar (presupuestos, pedidos, albaranes ya facturados).
    #[default]
    Emitido,
    /// Con importe pendiente y ningún plazo vencido.
    Pendiente,
    /// Algún plazo no pagado ha vencido.
    Vencido,
    /// Cobrado (o pagado, en compras) por completo.
    Cobrado,
    Anulado,
    /// Factura con una rectificativa vigente.
    Rectificado,
}

pub fn numero_visible(serie: &str, ejercicio: i32, numero: Option<u32>) -> String {
    let Some(numero) = numero else { return "(borrador)".into() };
    let base = format!("{:02}{:05}", ejercicio.rem_euclid(100), numero);
    if serie.is_empty() { base } else { format!("{serie}/{base}") }
}

/// Criterios de búsqueda de documentos; los campos vacíos no filtran.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FiltroDocumentos {
    pub tipo: Option<TipoDocumento>,
    pub serie: Option<String>,
    pub ejercicio: Option<i32>,
    pub tercero_id: Option<i64>,
    /// Texto en número visible, nombre o NIF del tercero.
    pub texto: String,
    pub desde: Option<NaiveDate>,
    pub hasta: Option<NaiveDate>,
    pub estado: Option<Estado>,
    /// Solo con importe pendiente de cobro o pago.
    pub pendientes: bool,
    /// Solo los que no se han convertido en otro documento (albaranes sin facturar…).
    pub sin_convertir: bool,
    /// Solo los que tienen algún plazo vencido sin pagar. Depende de la fecha de hoy, así que lo
    /// aplica el caso de uso, no el repositorio.
    pub vencidos: bool,
}

impl FiltroDocumentos {
    pub fn de(tipo: TipoDocumento) -> Self {
        Self { tipo: Some(tipo), ..Default::default() }
    }

    pub fn admite(&self, d: &Documento) -> bool {
        let texto = self.texto.trim().to_lowercase();
        self.tipo.is_none_or(|t| t == d.datos.tipo)
            && self.serie.as_ref().is_none_or(|s| s.eq_ignore_ascii_case(&d.datos.serie))
            && self.ejercicio.is_none_or(|e| e == d.ejercicio)
            && self.tercero_id.is_none_or(|t| Some(t) == d.datos.tercero.id)
            && self.desde.is_none_or(|f| d.datos.fecha >= f)
            && self.hasta.is_none_or(|f| d.datos.fecha <= f)
            && self.estado.is_none_or(|e| e == d.estado)
            && (!self.pendientes || !d.pendiente.is_zero())
            && (!self.sin_convertir || d.destino.is_none())
            && (texto.is_empty()
                || d.numero_visible().to_lowercase().contains(&texto)
                || d.datos.tercero.nombre.to_lowercase().contains(&texto)
                || d.datos.tercero.nif.to_lowercase().contains(&texto))
    }
}

/// Resumen para listas y búsquedas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResumenDocumento {
    pub id: i64,
    pub tipo: TipoDocumento,
    pub serie: String,
    pub ejercicio: i32,
    pub numero: Option<u32>,
    pub numero_visible: String,
    pub fecha: NaiveDate,
    pub tercero_id: Option<i64>,
    pub tercero: String,
    pub nif: String,
    pub base_imponible: Decimal,
    pub total: Decimal,
    pub pendiente: Decimal,
    pub estado: Estado,
    pub convertido: bool,
    /// Vencimiento del primer plazo sin pagar.
    pub vencimiento_pendiente: Option<NaiveDate>,
    /// Factura rectificada por otra no anulada.
    pub rectificada: bool,
    /// Factura que rectifica esta (si es rectificativa).
    pub rectifica: Option<i64>,
    /// Calculada por el caso de uso con la fecha de hoy ([`ResumenDocumento::con_situacion`]).
    pub situacion: Situacion,
}

impl ResumenDocumento {
    /// Completa la situación a fecha `hoy`.
    pub fn con_situacion(mut self, hoy: NaiveDate) -> Self {
        self.situacion = match self.estado {
            Estado::Borrador => Situacion::Borrador,
            Estado::Anulado => Situacion::Anulado,
            Estado::Emitido if self.rectificada => Situacion::Rectificado,
            // Lo que se convierte en otro documento cobra a través de él (salvo que ya estuviera cobrado).
            Estado::Emitido if !self.tipo.tiene_cobros() || (self.convertido && !self.pendiente.is_zero()) => {
                Situacion::Emitido
            }
            Estado::Emitido if self.pendiente.is_zero() => Situacion::Cobrado,
            Estado::Emitido if self.vencimiento_pendiente.is_some_and(|v| v < hoy) => Situacion::Vencido,
            Estado::Emitido => Situacion::Pendiente,
        };
        self
    }
}

impl From<&Documento> for ResumenDocumento {
    fn from(d: &Documento) -> Self {
        Self {
            id: d.id,
            tipo: d.datos.tipo,
            serie: d.datos.serie.clone(),
            ejercicio: d.ejercicio,
            numero: d.numero,
            numero_visible: d.numero_visible(),
            fecha: d.datos.fecha,
            tercero_id: d.datos.tercero.id,
            tercero: d.datos.tercero.nombre.clone(),
            nif: d.datos.tercero.nif.clone(),
            base_imponible: d.totales.base_imponible,
            total: d.totales.total,
            pendiente: d.pendiente,
            estado: d.estado,
            convertido: d.destino.is_some(),
            vencimiento_pendiente: d.datos.plazos.iter().filter(|p| !p.pagado).map(|p| p.vencimiento).min(),
            rectificada: false,
            rectifica: d.rectifica,
            situacion: Situacion::default(),
        }
    }
}

/// Líneas de una factura a partir de varios documentos: una cabecera de comentario por documento
/// (como "Usar cabeceras como separadores" de FactuCont) y las líneas sin volver a mover existencias
/// si el origen ya lo hizo.
pub fn lineas_de_conversion(origenes: &[Documento], destino: TipoDocumento, cabeceras: bool) -> Vec<Linea> {
    let mut lineas = Vec::new();
    for origen in origenes {
        if cabeceras && origenes.len() > 1 {
            lineas.push(Linea::comentario(format!(
                "===== {} nº {} de {} =====",
                origen.datos.tipo.nombre(),
                origen.numero_visible(),
                origen.datos.fecha.format("%d/%m/%Y")
            )));
        }
        let ya_movio = origen.signo_stock() != 0;
        let destino_mueve = !matches!(destino, TipoDocumento::Presupuesto);
        lineas.extend(origen.datos.lineas.iter().map(|l| Linea { mueve_stock: l.mueve_stock && !ya_movio && destino_mueve, ..l.clone() }));
    }
    lineas
}

/// Líneas de una rectificativa por diferencias que anula íntegramente la factura original.
pub fn lineas_rectificativa_total(original: &Documento) -> Vec<Linea> {
    original
        .datos
        .lineas
        .iter()
        .map(|l| if l.comentario { l.clone() } else { Linea { cantidad: -l.cantidad, ..l.clone() } })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calculo::{RecargoVigente, calcular};
    use rust_decimal_macros::dec;

    fn fecha() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 10, 20).unwrap()
    }

    fn linea(articulo: Option<i64>, cantidad: Decimal, precio: Decimal) -> Linea {
        Linea { articulo_id: articulo, descripcion: "Tornillo".into(), cantidad, precio, iva: dec!(21), ..Default::default() }
    }

    fn documento(tipo: TipoDocumento, estado: Estado, lineas: Vec<Linea>) -> Documento {
        let mut datos = DatosDocumento::nuevo(tipo, fecha());
        datos.tercero.nombre = "Cliente 1".into();
        datos.lineas = lineas;
        let totales = calcular(&datos.lineas_calculo(), &datos.condiciones, &RecargoVigente);
        Documento {
            id: 1,
            ejercicio: 2026,
            numero: Some(1),
            estado,
            pendiente: totales.total,
            totales,
            datos,
            origenes: vec![],
            destino: None,
            rectifica: None,
            motivo: String::new(),
        }
    }

    #[test]
    fn numeracion_visible_como_factucont() {
        assert_eq!(numero_visible("", 2026, Some(1)), "2600001");
        assert_eq!(numero_visible("B", 2026, Some(42)), "B/2600042");
        assert_eq!(numero_visible("", 2026, None), "(borrador)");
    }

    #[test]
    fn factura_emitida_es_inmutable_y_no_se_borra() {
        let f = documento(TipoDocumento::Factura, Estado::Emitido, vec![]);
        assert!(f.modificable().is_err());
        assert!(f.borrable().is_err());
        let borrador = Documento { estado: Estado::Borrador, numero: None, ..f };
        assert!(borrador.modificable().is_ok());
        assert!(borrador.borrable().is_ok());
    }

    #[test]
    fn acciones_segun_el_estado() {
        let borrador = Documento { estado: Estado::Borrador, numero: None, ..documento(TipoDocumento::Factura, Estado::Borrador, vec![]) };
        let a = borrador.acciones();
        assert!(a.emitir && a.bloqueo_modificar.is_none() && a.bloqueo_borrar.is_none());
        assert!(!a.anular && !a.rectificar && a.convertir_a.is_empty());

        let emitida = documento(TipoDocumento::Factura, Estado::Emitido, vec![]).acciones();
        assert!(emitida.bloqueo_modificar.unwrap().contains("rectificativa"));
        assert!(emitida.anular && emitida.rectificar && emitida.marcar_plazos && !emitida.emitir);

        let mut albaran = documento(TipoDocumento::Albaran, Estado::Emitido, vec![]);
        assert_eq!(albaran.acciones().convertir_a, [TipoDocumento::Factura]);
        albaran.destino = Some(9);
        assert!(albaran.acciones().convertir_a.is_empty());
        assert!(!albaran.acciones().anular);

        let pedido = documento(TipoDocumento::PedidoProveedor, Estado::Emitido, vec![]).acciones();
        assert!(pedido.recibir);
        assert!(!documento(TipoDocumento::Factura, Estado::Anulado, vec![]).acciones().marcar_plazos);
    }

    #[test]
    fn situacion_para_las_listas() {
        let hoy = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        let mut f = documento(TipoDocumento::Factura, Estado::Emitido, vec![linea(None, dec!(1), dec!(100))]);
        f.datos.plazos = vec![crate::plazos::Plazo { numero: 1, vencimiento: fecha(), importe: f.totales.total, pagado: false }];
        let r = ResumenDocumento::from(&f);
        assert_eq!(r.vencimiento_pendiente, Some(fecha()));
        assert_eq!(r.clone().con_situacion(fecha()).situacion, Situacion::Pendiente, "vence hoy: aún no está vencida");
        assert_eq!(r.clone().con_situacion(hoy).situacion, Situacion::Vencido);
        let cobrada = ResumenDocumento { pendiente: Decimal::ZERO, ..r.clone() };
        assert_eq!(cobrada.con_situacion(hoy).situacion, Situacion::Cobrado);
        let rectificada = ResumenDocumento { rectificada: true, ..r.clone() };
        assert_eq!(rectificada.con_situacion(hoy).situacion, Situacion::Rectificado);
        let anulada = ResumenDocumento { estado: Estado::Anulado, ..r.clone() };
        assert_eq!(anulada.con_situacion(hoy).situacion, Situacion::Anulado);
        let borrador = ResumenDocumento { estado: Estado::Borrador, ..r.clone() };
        assert_eq!(borrador.con_situacion(hoy).situacion, Situacion::Borrador);
        let facturado = ResumenDocumento { tipo: TipoDocumento::Albaran, convertido: true, ..r.clone() };
        assert_eq!(facturado.con_situacion(hoy).situacion, Situacion::Emitido, "se cobra en la factura");
        let presupuesto = ResumenDocumento { tipo: TipoDocumento::Presupuesto, ..r };
        assert_eq!(presupuesto.con_situacion(hoy).situacion, Situacion::Emitido);
    }

    #[test]
    fn albaran_convertido_queda_bloqueado() {
        let mut a = documento(TipoDocumento::Albaran, Estado::Emitido, vec![]);
        assert!(a.modificable().is_ok());
        a.destino = Some(7);
        assert!(a.modificable().is_err());
        assert!(a.borrable().is_err());
    }

    #[test]
    fn movimientos_de_almacen_por_tipo() {
        let lineas = vec![linea(Some(10), dec!(10), dec!(10)), linea(None, dec!(1), dec!(4)), Linea::comentario("nota")];
        assert_eq!(documento(TipoDocumento::Albaran, Estado::Emitido, lineas.clone()).movimientos_stock(), [(10, dec!(-10))]);
        assert_eq!(documento(TipoDocumento::Gasto, Estado::Emitido, lineas.clone()).movimientos_stock(), [(10, dec!(10))]);
        assert!(documento(TipoDocumento::Presupuesto, Estado::Emitido, lineas.clone()).movimientos_stock().is_empty());
        assert!(documento(TipoDocumento::Factura, Estado::Borrador, lineas.clone()).movimientos_stock().is_empty());
        assert!(documento(TipoDocumento::Factura, Estado::Anulado, lineas.clone()).movimientos_stock().is_empty());
        let mut pedido = documento(TipoDocumento::PedidoProveedor, Estado::Emitido, lineas);
        assert!(pedido.movimientos_stock().is_empty());
        pedido.datos.recibido = true;
        assert_eq!(pedido.movimientos_stock(), [(10, dec!(10))]);
    }

    #[test]
    fn facturar_albaranes_no_vuelve_a_mover_existencias() {
        // Paso 11 de la demo: dos albaranes en una factura, con cabeceras separadoras.
        let mut a1 = documento(TipoDocumento::Albaran, Estado::Emitido, vec![linea(None, dec!(380), dec!(0.09))]);
        let mut a2 = documento(TipoDocumento::Albaran, Estado::Emitido, vec![linea(Some(10), dec!(10), dec!(10))]);
        a2.numero = Some(2);
        a1.id = 1;
        a2.id = 2;
        let lineas = lineas_de_conversion(&[a1, a2], TipoDocumento::Factura, true);
        assert_eq!(lineas.len(), 4);
        assert_eq!(lineas[0].descripcion, "===== albarán nº 2600001 de 20/10/2026 =====");
        assert!(lineas[0].comentario);
        assert!(lineas.iter().all(|l| !l.mueve_stock));
    }

    #[test]
    fn facturar_presupuesto_si_mueve_existencias() {
        let p = documento(TipoDocumento::Presupuesto, Estado::Emitido, vec![linea(Some(10), dec!(2), dec!(5))]);
        let lineas = lineas_de_conversion(&[p], TipoDocumento::Factura, true);
        assert_eq!(lineas.len(), 1, "sin cabecera si hay un único origen");
        assert!(lineas[0].mueve_stock);
    }

    #[test]
    fn rectificativa_total_invierte_cantidades() {
        let f = documento(TipoDocumento::Factura, Estado::Emitido, vec![linea(Some(10), dec!(3), dec!(10)), Linea::comentario("x")]);
        let lineas = lineas_rectificativa_total(&f);
        assert_eq!(lineas[0].cantidad, dec!(-3));
        assert!(lineas[1].comentario);
        let t = calcular(&lineas.iter().map(Linea::calculo).collect::<Vec<_>>(), &Condiciones::default(), &RecargoVigente);
        assert_eq!(t.total, dec!(-36.30));
    }

    #[test]
    fn validacion_para_emitir() {
        let mut datos = DatosDocumento::nuevo(TipoDocumento::Factura, fecha());
        assert!(datos.clone().validar(false).is_ok(), "un borrador vacío es válido");
        let campos: Vec<_> = datos.clone().validar(true).unwrap_err().0.into_iter().map(|e| e.campo).collect();
        assert_eq!(campos, ["tercero", "tercero.nif", "lineas"]);
        datos.serie = " b ".into();
        datos.tercero = Tercero { nombre: "Cliente".into(), nif: "75546719e".into(), ..Default::default() };
        datos.lineas = vec![linea(None, dec!(1), dec!(1))];
        let valido = datos.validar(true).unwrap();
        assert_eq!((valido.serie.as_str(), valido.tercero.nif.as_str(), valido.tercero.pais.as_str()), ("B", "75546719E", "ES"));
    }

    #[test]
    fn tique_admite_cliente_anonimo_y_gasto_exige_su_numero() {
        let mut tique = DatosDocumento::nuevo(TipoDocumento::Tique, fecha());
        tique.lineas = vec![linea(None, dec!(1), dec!(1))];
        assert!(tique.validar(true).is_ok());
        let mut gasto = DatosDocumento::nuevo(TipoDocumento::Gasto, fecha());
        gasto.tercero.nombre = "Proveedor".into();
        gasto.lineas = vec![linea(None, dec!(1), dec!(1))];
        let campos: Vec<_> = gasto.validar(true).unwrap_err().0.into_iter().map(|e| e.campo).collect();
        assert_eq!(campos, ["referencia_externa"]);
    }
}
