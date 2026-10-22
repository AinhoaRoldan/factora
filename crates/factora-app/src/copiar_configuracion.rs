//! Copiar la configuración de una empresa a otras: tipos de IVA, formas de pago, listas, opciones
//! de funcionamiento… para no repetir 200 veces el mismo cambio.
//!
//! Qué se copia lo elige quien lo pide. **Lo que ya hay en la empresa de destino no se pisa**: las
//! listas (tipos de IVA, epígrafes, formas de pago, familias, rutas, conceptos bancarios) solo
//! reciben lo que les falta, y una forma de pago que ya existe con ese nombre solo cambia si se
//! pide expresamente. Las opciones de funcionamiento y los textos sí se igualan a los del origen,
//! porque no hay nada que «combinar»; por eso, **sin confirmar solo se simula** y se informa de
//! qué cambiaría en cada empresa.
//!
//! No se copian los datos propios de cada empresa (NIF, dirección, IBAN, retención…), el
//! certificado, el envío automático a la AEAT ni el sufijo de los recibos bancarios.
//! Las series no son un ajuste: existen en cuanto se graba un documento en ellas, así que no hay
//! nada que copiar.

use factora_core::configuracion::Configuracion;
use factora_core::empresa::{DatosEmpresa, ResumenEmpresa};
use factora_core::listas::{FormaPagoGuardada, Lista};
use serde::{Deserialize, Serialize};

use crate::error::ErrorApp;
use crate::multiempresa::{Progreso, texto_error};
use crate::{Aplicacion, GestorEmpresas};

/// Cada bloque de configuración que se puede copiar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum ElementoConfiguracion {
    /// Tipos de IVA de las líneas (se añaden los que falten).
    TiposIva,
    /// Epígrafes de gasto (se añaden los que falten).
    Epigrafes,
    /// Formas de pago (se añaden las que falten por nombre).
    FormasPago,
    /// Familias de artículos (se añaden las que falten).
    Familias,
    /// Rutas comerciales (se añaden las que falten).
    Rutas,
    /// Sugerencias del concepto de los apuntes bancarios (se añaden las que falten).
    ConceptosBancarios,
    /// Opciones de funcionamiento (resumir artículos, descuentos, avisos, límite de tiques…): se igualan.
    Funcionamiento,
    /// Textos COPIA y DUPLICADO de los formatos: se igualan.
    Textos,
}

impl ElementoConfiguracion {
    pub const TODOS: [Self; 8] = [
        Self::TiposIva,
        Self::Epigrafes,
        Self::FormasPago,
        Self::Familias,
        Self::Rutas,
        Self::ConceptosBancarios,
        Self::Funcionamiento,
        Self::Textos,
    ];

    pub fn nombre(self) -> &'static str {
        match self {
            Self::TiposIva => "tipos de IVA",
            Self::Epigrafes => "epígrafes de gasto",
            Self::FormasPago => "formas de pago",
            Self::Familias => "familias",
            Self::Rutas => "rutas",
            Self::ConceptosBancarios => "conceptos bancarios",
            Self::Funcionamiento => "opciones de funcionamiento",
            Self::Textos => "textos de copia y duplicado",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct SolicitudCopiaConfiguracion {
    /// Código de la empresa de la que se copia.
    pub origen: String,
    /// Códigos de las empresas a las que se copia (no puede incluir el origen).
    pub destinos: Vec<String>,
    pub elementos: Vec<ElementoConfiguracion>,
    /// Cambiar también los vencimientos de las formas de pago que ya existen con el mismo nombre.
    #[serde(default)]
    pub actualizar_formas_pago: bool,
    /// Confirmación expresa. `false` (por omisión): solo simula y no cambia nada.
    #[serde(default)]
    pub confirmar: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct CambioConfiguracion {
    pub elemento: ElementoConfiguracion,
    /// Qué cambia («añade 2: Transferencia, Recibo»).
    pub detalle: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum EstadoCopiaConfiguracion {
    /// Simulación: cambiaría.
    Cambiaria,
    Aplicada,
    /// Ya tenía todo lo que se copia.
    SinCambios,
    Fallida,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResultadoCopiaConfiguracion {
    pub empresa: ResumenEmpresa,
    pub estado: EstadoCopiaConfiguracion,
    pub cambios: Vec<CambioConfiguracion>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct InformeCopiaConfiguracion {
    pub origen: ResumenEmpresa,
    pub simulado: bool,
    pub empresas: Vec<ResultadoCopiaConfiguracion>,
    pub aplicadas: usize,
    pub sin_cambios: usize,
    pub fallidas: usize,
}

/// Lo que se lee del origen una sola vez.
struct Origen {
    empresa: DatosEmpresa,
    configuracion: Configuracion,
    formas_pago: Vec<FormaPagoGuardada>,
    familias: Vec<String>,
    rutas: Vec<String>,
}

impl Origen {
    fn leer(app: &Aplicacion) -> Result<Self, ErrorApp> {
        Ok(Self {
            empresa: app.empresa.obtener()?,
            configuracion: app.configuracion.obtener()?,
            formas_pago: app.formas_pago.listar()?,
            familias: app.listas.obtener(Lista::Familias)?,
            rutas: app.listas.obtener(Lista::Rutas)?,
        })
    }
}

/// Elementos de `origen` que no están en `destino` (sin distinguir mayúsculas), en el orden del origen.
fn faltan<T: Clone>(origen: &[T], destino: &[T], igual: impl Fn(&T, &T) -> bool) -> Vec<T> {
    let mut faltan: Vec<T> = Vec::new();
    for o in origen {
        if !destino.iter().chain(faltan.iter()).any(|d| igual(d, o)) {
            faltan.push(o.clone());
        }
    }
    faltan
}

fn mismo_texto(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

fn anade(elemento: ElementoConfiguracion, nuevos: &[impl ToString]) -> Option<CambioConfiguracion> {
    (!nuevos.is_empty()).then(|| CambioConfiguracion {
        elemento,
        detalle: format!("añade {}: {}", nuevos.len(), nuevos.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")),
    })
}

/// Aplica (o simula) la copia en una empresa y devuelve los cambios.
fn copiar(destino: &Aplicacion, origen: &Origen, s: &SolicitudCopiaConfiguracion) -> Result<Vec<CambioConfiguracion>, ErrorApp> {
    use ElementoConfiguracion::*;
    let pide = |e| s.elementos.contains(&e);
    let mut cambios = Vec::new();

    // Datos de la empresa (IVA y epígrafes): un solo guardado.
    let mut empresa = destino.empresa.obtener()?;
    let mut empresa_cambia = false;
    if pide(TiposIva) {
        let nuevos = faltan(&origen.empresa.tipos_iva, &empresa.tipos_iva, |a, b| a == b);
        if let Some(c) = anade(TiposIva, &nuevos) {
            empresa.tipos_iva.extend(nuevos);
            cambios.push(c);
            empresa_cambia = true;
        }
    }
    if pide(Epigrafes) {
        let nuevos = faltan(&origen.empresa.epigrafes_gasto, &empresa.epigrafes_gasto, |a, b| mismo_texto(a, b));
        if let Some(c) = anade(Epigrafes, &nuevos) {
            empresa.epigrafes_gasto.extend(nuevos);
            cambios.push(c);
            empresa_cambia = true;
        }
    }
    if empresa_cambia && s.confirmar {
        destino.empresa.actualizar(empresa)?;
    }

    if pide(FormasPago) {
        let actuales = destino.formas_pago.listar()?;
        let mut nuevas = Vec::new();
        let mut cambiadas = Vec::new();
        for f in &origen.formas_pago {
            match actuales.iter().find(|a| mismo_texto(&a.forma.nombre, &f.forma.nombre)) {
                None => {
                    nuevas.push(f.forma.nombre.clone());
                    if s.confirmar {
                        destino.formas_pago.crear(f.forma.clone())?;
                    }
                }
                Some(a) if s.actualizar_formas_pago && a.forma.vencimientos != f.forma.vencimientos => {
                    cambiadas.push(a.forma.nombre.clone());
                    if s.confirmar {
                        destino.formas_pago.actualizar(a.id, f.forma.clone())?;
                    }
                }
                Some(_) => {}
            }
        }
        cambios.extend(anade(FormasPago, &nuevas));
        if !cambiadas.is_empty() {
            cambios.push(CambioConfiguracion {
                elemento: FormasPago,
                detalle: format!("cambia los vencimientos de {}: {}", cambiadas.len(), cambiadas.join(", ")),
            });
        }
    }

    for (elemento, lista, valores) in [(Familias, Lista::Familias, &origen.familias), (Rutas, Lista::Rutas, &origen.rutas)] {
        if pide(elemento) {
            let mut actuales = destino.listas.obtener(lista)?;
            let nuevos = faltan(valores, &actuales, |a, b| mismo_texto(a, b));
            if let Some(c) = anade(elemento, &nuevos) {
                cambios.push(c);
                if s.confirmar {
                    actuales.extend(nuevos);
                    destino.listas.guardar(lista, actuales)?;
                }
            }
        }
    }

    // Configuración: un solo guardado con todo lo pedido.
    let mut configuracion = destino.configuracion.obtener()?;
    let original = configuracion.clone();
    let o = &origen.configuracion;
    if pide(ConceptosBancarios) {
        let nuevos = faltan(&o.conceptos_bancarios, &configuracion.conceptos_bancarios, |a, b| mismo_texto(a, b));
        if let Some(c) = anade(ConceptosBancarios, &nuevos) {
            configuracion.conceptos_bancarios.extend(nuevos);
            cambios.push(c);
        }
    }
    if pide(Funcionamiento) {
        let mut diferencias = Vec::new();
        macro_rules! igualar {
            ($($campo:ident => $nombre:expr),+ $(,)?) => {$(
                if configuracion.$campo != o.$campo {
                    diferencias.push($nombre);
                    configuracion.$campo = o.$campo;
                }
            )+};
        }
        igualar!(
            resumir_articulos => "resumir artículos",
            descuento_cliente => "destino del descuento",
            aviso_existencias => "aviso de existencias",
            borrar_plazos_pagados => "borrar plazos pagados",
            actualizar_precio_compra => "actualizar precio de compra",
            ajustar_iva_tiques => "ajustar IVA de tiques",
            concatenar_comentarios => "concatenar comentarios",
            limitar_tiques => "limitar tiques",
            limite_tique => "límite de tique",
            aviso_albaranes => "aviso de albaranes",
            dias_aviso_albaranes => "días de aviso de albaranes",
        );
        if !diferencias.is_empty() {
            cambios.push(CambioConfiguracion { elemento: Funcionamiento, detalle: format!("iguala: {}", diferencias.join(", ")) });
        }
    }
    if pide(Textos) {
        let mut diferencias = Vec::new();
        if configuracion.texto_copia != o.texto_copia {
            diferencias.push("COPIA");
            configuracion.texto_copia = o.texto_copia.clone();
        }
        if configuracion.texto_duplicado != o.texto_duplicado {
            diferencias.push("DUPLICADO");
            configuracion.texto_duplicado = o.texto_duplicado.clone();
        }
        if !diferencias.is_empty() {
            cambios.push(CambioConfiguracion { elemento: Textos, detalle: format!("iguala: {}", diferencias.join(", ")) });
        }
    }
    if configuracion != original && s.confirmar {
        destino.configuracion.actualizar(configuracion)?;
    }
    Ok(cambios)
}

impl GestorEmpresas {
    /// Copia la configuración elegida de la empresa de origen a las de destino (o la simula si no
    /// se confirma). No abre ni cambia la empresa que esté abierta en la interfaz.
    pub fn copiar_configuracion(&self, s: &SolicitudCopiaConfiguracion, progreso: Progreso<'_>) -> Result<InformeCopiaConfiguracion, ErrorApp> {
        if s.elementos.is_empty() {
            return Err(ErrorApp::NoPermitido { mensaje: "elige qué copiar".into() });
        }
        if s.destinos.is_empty() {
            return Err(ErrorApp::NoPermitido { mensaje: "elige a qué empresas copiar".into() });
        }
        if s.destinos.contains(&s.origen) {
            return Err(ErrorApp::NoPermitido { mensaje: "la empresa de origen no puede ser también de destino".into() });
        }
        let app_origen = self.abrir(&s.origen)?;
        let origen = Origen::leer(&app_origen)?;
        let resumen_origen = origen.empresa.resumen();
        let resultados = self.recorrer(self.elegir(Some(&s.destinos))?, progreso, |_, app| copiar(app, &origen, s));
        let empresas: Vec<ResultadoCopiaConfiguracion> = resultados
            .into_iter()
            .map(|(empresa, r)| match r {
                Ok(cambios) => ResultadoCopiaConfiguracion {
                    estado: match (cambios.is_empty(), s.confirmar) {
                        (true, _) => EstadoCopiaConfiguracion::SinCambios,
                        (false, true) => EstadoCopiaConfiguracion::Aplicada,
                        (false, false) => EstadoCopiaConfiguracion::Cambiaria,
                    },
                    empresa,
                    cambios,
                    error: None,
                },
                Err(e) => ResultadoCopiaConfiguracion {
                    empresa,
                    estado: EstadoCopiaConfiguracion::Fallida,
                    cambios: vec![],
                    error: Some(texto_error(&e)),
                },
            })
            .collect();
        let cuenta = |estado| empresas.iter().filter(|e| e.estado == estado).count();
        Ok(InformeCopiaConfiguracion {
            origen: resumen_origen,
            simulado: !s.confirmar,
            aplicadas: cuenta(EstadoCopiaConfiguracion::Aplicada),
            sin_cambios: cuenta(EstadoCopiaConfiguracion::SinCambios),
            fallidas: cuenta(EstadoCopiaConfiguracion::Fallida),
            empresas,
        })
    }
}
