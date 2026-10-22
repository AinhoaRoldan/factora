//! Casos de uso de documentos: alta, modificación, emisión, conversión, rectificación y cobros.

use std::sync::Arc;

use chrono::NaiveDate;
use factora_core::calculo::{Condiciones, TablaRecargo, calcular};
use factora_core::documento::{
    self, Acciones, DatosDocumento, Documento, Estado, FiltroDocumentos, Lado, Linea, ResumenDocumento,
    SERIE_RECTIFICATIVAS, Situacion, Tercero, TipoDocumento,
};
use factora_core::plazos::{self, FormaPago, Plazo, Vencimiento};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use factora_core::configuracion::Configuracion;

use crate::configuracion::RepositorioConfiguracion;
use crate::error::{ErrorApp, ErrorRepositorio};
use crate::reglas::{EfectoDocumentos, ReglaDocumentos};
use crate::reloj::Reloj;
use crate::verifactu::{GeneradorRegistro, RegistroFiscal, SinRegistro};
use crate::{RepositorioClientes, RepositorioEmpresa};
use crate::{RepositorioArticulos, RepositorioProveedores};

const ENTIDAD: &str = "documento";

/// Puerto de persistencia de documentos (con sus líneas, plazos y vínculos).
pub trait RepositorioDocumentos: Send + Sync {
    fn listar_documentos(&self, filtro: &FiltroDocumentos) -> Result<Vec<ResumenDocumento>, ErrorRepositorio>;
    /// Documentos completos que cumplen el filtro (para informes y libros).
    fn documentos(&self, filtro: &FiltroDocumentos) -> Result<Vec<Documento>, ErrorRepositorio>;
    fn obtener_documento(&self, id: i64) -> Result<Option<Documento>, ErrorRepositorio>;
    fn ultimo_numero(&self, tipo: TipoDocumento, serie: &str, ejercicio: i32) -> Result<Option<u32>, ErrorRepositorio>;
    /// Series usadas en un tipo de documento.
    fn series(&self, tipo: TipoDocumento) -> Result<Vec<String>, ErrorRepositorio>;
    /// Guarda varios documentos en una transacción: los de `id == 0` se insertan y reciben su id.
    /// Un `destino == Some(0)` se refiere al documento insertado en el mismo lote.
    fn guardar_documentos(&self, documentos: &mut [Documento]) -> Result<(), ErrorRepositorio>;
    /// Como [`Self::guardar_documentos`], y en la **misma transacción** añade el registro de
    /// facturación de cada documento que tenga generador (`registros[i]` es el del documento `i`,
    /// ya guardado y con su id): si falla uno cualquiera no se guarda nada.
    fn guardar_documentos_con_registros(
        &self,
        documentos: &mut [Documento],
        registros: Vec<Option<GeneradorRegistro>>,
    ) -> Result<(), ErrorRepositorio>;
    /// Borra el documento y deja sus orígenes sin destino, en una transacción.
    fn borrar_documento(&self, id: i64) -> Result<bool, ErrorRepositorio>;
}

/// Opciones de *Operaciones → Facturar albaranes / presupuestos / tiques / pedidos*.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct OpcionesConversion {
    /// Fecha del nuevo documento (por defecto, hoy).
    pub fecha: Option<NaiveDate>,
    /// Serie del nuevo documento (por defecto, la de los orígenes).
    pub serie: Option<String>,
    /// Línea de cabecera por cada documento de origen (por defecto sí).
    pub sin_cabeceras: bool,
    /// Cliente de la factura cuando se facturan tiques anónimos.
    pub tercero: Option<Tercero>,
}

/// Datos para rellenar un documento nuevo a partir de un cliente o un proveedor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct PropuestaTercero {
    pub tercero: Tercero,
    pub condiciones: Condiciones,
    /// Clientes: agente asignado y su % de comisión para este cliente.
    #[serde(default)]
    pub agente_id: Option<i64>,
    #[serde(default)]
    pub comision: Decimal,
    /// Clientes: tarifa de precios (1 a 3) con que se proponen las líneas; proveedores: 0 (precio de compra).
    #[serde(default)]
    pub tarifa: u8,
    /// Clientes: % de descuento habitual (al documento o a las líneas, según la configuración).
    #[serde(default)]
    pub descuento: Decimal,
    /// Proveedores: epígrafe de gasto habitual.
    #[serde(default)]
    pub epigrafe: Option<usize>,
}

#[derive(Clone)]
pub struct ServicioDocumentos {
    documentos: Arc<dyn RepositorioDocumentos>,
    clientes: Arc<dyn RepositorioClientes>,
    empresa: Arc<dyn RepositorioEmpresa>,
    recargos: Arc<dyn TablaRecargo + Send + Sync>,
    reloj: Arc<dyn Reloj>,
    registro: Arc<dyn RegistroFiscal>,
    maestros: Option<Maestros>,
    reglas: Vec<Arc<dyn ReglaDocumentos>>,
    efectos: Vec<Arc<dyn EfectoDocumentos>>,
    configuracion: Option<Arc<dyn RepositorioConfiguracion>>,
}

/// Ficheros de proveedores y artículos de los que se proponen datos para los documentos.
#[derive(Clone)]
struct Maestros {
    proveedores: Arc<dyn RepositorioProveedores>,
    articulos: Arc<dyn RepositorioArticulos>,
}

impl ServicioDocumentos {
    pub fn new(
        documentos: Arc<dyn RepositorioDocumentos>,
        clientes: Arc<dyn RepositorioClientes>,
        empresa: Arc<dyn RepositorioEmpresa>,
        recargos: Arc<dyn TablaRecargo + Send + Sync>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self {
            documentos,
            clientes,
            empresa,
            recargos,
            reloj,
            registro: Arc::new(SinRegistro),
            maestros: None,
            reglas: Vec::new(),
            efectos: Vec::new(),
            configuracion: None,
        }
    }

    /// Añade un efecto que se ejecuta después de guardar un documento.
    pub fn con_efecto(mut self, efecto: Arc<dyn EfectoDocumentos>) -> Self {
        self.efectos.push(efecto);
        self
    }

    /// Configuración de la empresa (IVA de los tiques, borrado de plazos pagados). Sin ella se
    /// usan los valores por omisión.
    pub fn con_configuracion(mut self, configuracion: Arc<dyn RepositorioConfiguracion>) -> Self {
        self.configuracion = Some(configuracion);
        self
    }

    fn configuracion(&self) -> Result<Configuracion, ErrorApp> {
        match &self.configuracion {
            Some(r) => Ok(r.obtener_configuracion()?.unwrap_or_default()),
            None => Ok(Configuracion::default()),
        }
    }

    /// Añade una regla que se comprueba antes de guardar o borrar cualquier documento.
    pub fn con_regla(mut self, regla: Arc<dyn ReglaDocumentos>) -> Self {
        self.reglas.push(regla);
        self
    }

    /// Registro fiscal (Veri*factu) al que se notifican emisiones y anulaciones.
    pub fn con_registro_fiscal(self, registro: Arc<dyn RegistroFiscal>) -> Self {
        Self { registro, ..self }
    }

    /// Conecta los ficheros de proveedores y artículos (propuestas de proveedor y de línea).
    pub fn con_maestros(mut self, proveedores: Arc<dyn RepositorioProveedores>, articulos: Arc<dyn RepositorioArticulos>) -> Self {
        self.maestros = Some(Maestros { proveedores, articulos });
        self
    }

    fn maestros(&self) -> Result<&Maestros, ErrorApp> {
        self.maestros.as_ref().ok_or_else(|| no_permitido("los ficheros de proveedores y artículos no están disponibles"))
    }

    /// Tercero y condiciones de compra de un proveedor: su retención y exención, el recargo de
    /// equivalencia si la empresa es minorista en recargo (el proveedor se lo repercute) y su
    /// epígrafe de gasto habitual.
    pub fn propuesta_proveedor(&self, proveedor_id: i64) -> Result<PropuestaTercero, ErrorApp> {
        let proveedor = self
            .maestros()?
            .proveedores
            .obtener_proveedor(proveedor_id)?
            .ok_or(ErrorApp::NoEncontrado { entidad: "proveedor", id: proveedor_id })?;
        let empresa = self.empresa()?;
        let p = &proveedor.datos;
        Ok(PropuestaTercero {
            tercero: Tercero {
                id: Some(proveedor.id),
                nombre: p.nombre_facturacion().to_string(),
                nif: p.nif.clone(),
                direccion: p.direccion.clone(),
                codigo_postal: p.codigo_postal.clone(),
                poblacion: p.poblacion.clone(),
                provincia: p.provincia.clone(),
                pais: p.pais.clone(),
            },
            condiciones: Condiciones {
                recargo_equivalencia: empresa.recargo_equivalencia && !p.exento_iva,
                retencion: p.retencion,
                exento: p.exento_iva,
                ..Default::default()
            },
            agente_id: None,
            comision: Decimal::ZERO,
            tarifa: 0,
            descuento: Decimal::ZERO,
            epigrafe: p.epigrafe,
        })
    }

    /// Línea con un artículo: código, descripción, precio de la `tarifa` (1 a 3; 0 = precio de
    /// compra) convertido si el documento y el artículo difieren en «IVA incluido», IVA y descuento
    /// propios. La cantidad es 1.
    pub fn propuesta_linea(&self, articulo_id: i64, tarifa: u8, iva_incluido_documento: bool) -> Result<Linea, ErrorApp> {
        let articulo = self
            .maestros()?
            .articulos
            .obtener_articulo(articulo_id)?
            .ok_or(ErrorApp::NoEncontrado { entidad: "artículo", id: articulo_id })?;
        articulo.linea(tarifa, iva_incluido_documento).map_err(|e| validacion("tarifa", &e))
    }

    /// Resúmenes con su situación a fecha de hoy (y el filtro de vencidos, que depende de ella).
    pub fn listar(&self, filtro: &FiltroDocumentos) -> Result<Vec<ResumenDocumento>, ErrorApp> {
        let hoy = self.reloj.hoy();
        Ok(self
            .documentos
            .listar_documentos(filtro)?
            .into_iter()
            .map(|r| r.con_situacion(hoy))
            .filter(|r| !filtro.vencidos || r.situacion == Situacion::Vencido)
            .collect())
    }

    /// Operaciones permitidas sobre un documento (y el motivo de las que no).
    pub fn acciones(&self, id: i64) -> Result<Acciones, ErrorApp> {
        Ok(self.obtener(id)?.acciones())
    }

    pub fn documentos(&self, filtro: &FiltroDocumentos) -> Result<Vec<Documento>, ErrorApp> {
        Ok(self.documentos.documentos(filtro)?)
    }

    pub fn obtener(&self, id: i64) -> Result<Documento, ErrorApp> {
        self.documentos.obtener_documento(id)?.ok_or(ErrorApp::NoEncontrado { entidad: ENTIDAD, id })
    }

    pub fn series(&self, tipo: TipoDocumento) -> Result<Vec<String>, ErrorApp> {
        Ok(self.documentos.series(tipo)?)
    }

    /// Número que recibiría el próximo documento emitido.
    pub fn siguiente_numero(&self, tipo: TipoDocumento, serie: &str, ejercicio: i32) -> Result<u32, ErrorApp> {
        Ok(self.documentos.ultimo_numero(tipo, &serie.trim().to_uppercase(), ejercicio)?.map_or(1, |n| n + 1))
    }

    /// Tercero y condiciones de venta de un cliente (recargo, retención de la empresa, exento), con
    /// su agente y comisión, su tarifa y su descuento habitual.
    pub fn propuesta_cliente(&self, cliente_id: i64) -> Result<PropuestaTercero, ErrorApp> {
        let cliente = self.clientes.obtener(cliente_id)?.ok_or(ErrorApp::NoEncontrado { entidad: "cliente", id: cliente_id })?;
        let empresa = self.empresa()?;
        let c = &cliente.datos;
        Ok(PropuestaTercero {
            tercero: Tercero {
                id: Some(cliente.id),
                nombre: c.nombre_facturacion().to_string(),
                nif: c.nif.clone(),
                direccion: c.direccion.clone(),
                codigo_postal: c.codigo_postal.clone(),
                poblacion: c.poblacion.clone(),
                provincia: c.provincia.clone(),
                pais: c.pais.clone(),
            },
            condiciones: Condiciones {
                recargo_equivalencia: c.recargo_equivalencia,
                retencion: if c.retiene { empresa.retencion } else { Decimal::ZERO },
                exento: c.exento_iva,
                ..Default::default()
            },
            agente_id: c.agente_id,
            comision: c.comision,
            tarifa: c.tarifa.clamp(1, 3),
            descuento: c.descuento,
            epigrafe: None,
        })
    }

    /// Guarda el lote con el registro de facturación del primer documento (el emitido, anulado o
    /// creado; los demás son orígenes liberados) en una única transacción: nunca queda una factura
    /// emitida sin su registro ni un registro sin su factura (art. 9 del Reglamento).
    fn guardar_con_registro(&self, lote: &mut [Documento]) -> Result<(), ErrorApp> {
        let mut registros: Vec<Option<GeneradorRegistro>> = (0..lote.len()).map(|_| None).collect();
        registros[0] = self.registro.preparar(&lote[0])?;
        Ok(self.documentos.guardar_documentos_con_registros(lote, registros)?)
    }

    /// Da de alta un documento. Si `emitir` es falso queda en borrador (solo facturas y tiques).
    pub fn crear(&self, datos: DatosDocumento, emitir: bool) -> Result<Documento, ErrorApp> {
        let emitir = emitir || !datos.tipo.es_fiscal();
        let datos = self.preparar(datos, emitir)?;
        if datos.tipo == TipoDocumento::Factura && datos.serie == SERIE_RECTIFICATIVAS {
            return Err(no_permitido("la serie R está reservada para las facturas rectificativas"));
        }
        let mut doc = self.nuevo_documento(datos, if emitir { Estado::Emitido } else { Estado::Borrador })?;
        self.comprobar_reglas(None, Some(&doc))?;
        self.borrar_si_pagado(&mut doc)?;
        self.guardar_con_registro(std::slice::from_mut(&mut doc))?;
        self.aplicar_efectos(&doc)?;
        Ok(doc)
    }

    /// Sustituye los datos de un documento modificable. Conserva número y plazos pagados.
    pub fn actualizar(&self, id: i64, datos: DatosDocumento) -> Result<Documento, ErrorApp> {
        let mut doc = self.obtener(id)?;
        let anterior = doc.clone();
        doc.modificable().map_err(no_permitido)?;
        if datos.tipo != doc.datos.tipo {
            return Err(no_permitido("no se puede cambiar el tipo de un documento: conviértelo"));
        }
        if doc.numero.is_some() && (datos.serie.trim().to_uppercase() != doc.datos.serie || datos.ejercicio() != doc.ejercicio) {
            return Err(no_permitido("la serie y el año de un documento numerado no se pueden cambiar"));
        }
        let mut anteriores = std::mem::take(&mut doc.datos.plazos);
        if anteriores.is_empty() && plazos_borrados(&anterior) {
            // Se cobró entero y se borraron sus plazos: lo cobrado sigue cobrado.
            anteriores = vec![Plazo { numero: 1, vencimiento: anterior.datos.fecha, importe: anterior.totales.total, pagado: true }];
        }
        let mut datos = self.preparar(datos, doc.estado == Estado::Emitido)?;
        doc.totales = calcular(&datos.lineas_calculo(), &datos.condiciones, self.recargos.as_ref());
        if datos.plazos.is_empty() {
            datos.plazos = plazos::recalcular(doc.totales.total, datos.fecha, &forma_pago(&datos), &anteriores);
        }
        doc.datos = datos;
        cuadrar_plazos(&doc)?;
        doc.pendiente = plazos::pendiente(&doc.datos.plazos);
        self.comprobar_reglas(Some(&anterior), Some(&doc))?;
        self.borrar_si_pagado(&mut doc)?;
        self.documentos.guardar_documentos(std::slice::from_mut(&mut doc))?;
        self.aplicar_efectos(&doc)?;
        Ok(doc)
    }

    /// Emite un borrador de factura o tique: recibe número y deja de ser modificable.
    pub fn emitir(&self, id: i64) -> Result<Documento, ErrorApp> {
        let mut doc = self.obtener(id)?;
        if doc.estado != Estado::Borrador {
            return Err(no_permitido(format!("el {} {} ya está emitido", doc.datos.tipo.nombre(), doc.numero_visible())));
        }
        doc.datos = doc.datos.clone().validar(true)?;
        doc.estado = Estado::Emitido;
        doc.numero = Some(self.siguiente_numero(doc.datos.tipo, &doc.datos.serie, doc.ejercicio)?);
        self.comprobar_reglas(None, Some(&doc))?;
        self.guardar_con_registro(std::slice::from_mut(&mut doc))?;
        Ok(doc)
    }

    pub fn borrar(&self, id: i64) -> Result<(), ErrorApp> {
        let doc = self.obtener(id)?;
        doc.borrable().map_err(no_permitido)?;
        self.comprobar_reglas(Some(&doc), None)?;
        // Los orígenes vuelven a quedar pendientes de convertir (sin el estado incoherente de FactuCont).
        self.documentos.borrar_documento(id)?;
        Ok(())
    }

    /// Anula una factura o tique emitido: conserva el número y deja de computar.
    pub fn anular(&self, id: i64, motivo: &str) -> Result<Documento, ErrorApp> {
        let mut doc = self.obtener(id)?;
        if !doc.datos.tipo.es_fiscal() || doc.estado != Estado::Emitido {
            return Err(no_permitido("solo se anulan facturas o tiques emitidos"));
        }
        if motivo.trim().is_empty() {
            return Err(validacion("motivo", "indica el motivo de la anulación"));
        }
        doc.estado = Estado::Anulado;
        doc.motivo = motivo.trim().to_string();
        doc.pendiente = Decimal::ZERO;
        self.comprobar_reglas(None, Some(&doc))?;
        let mut afectados = vec![doc];
        afectados.extend(self.liberar_origenes(&afectados[0])?);
        self.guardar_con_registro(&mut afectados)?;
        Ok(afectados.swap_remove(0))
    }

    /// Convierte uno o varios documentos en otro tipo (facturar albaranes, aceptar un presupuesto…).
    pub fn convertir(&self, ids: &[i64], destino: TipoDocumento, opciones: OpcionesConversion) -> Result<Documento, ErrorApp> {
        if ids.is_empty() {
            return Err(validacion("origenes", "elige al menos un documento"));
        }
        let mut origenes = ids.iter().map(|&id| self.obtener(id)).collect::<Result<Vec<_>, _>>()?;
        origenes.sort_by_key(|d| (d.datos.fecha, d.numero));
        let primero = &origenes[0];
        let tipo = primero.datos.tipo;
        if !tipo.conversiones().contains(&destino) {
            return Err(no_permitido(format!("un {} no se puede convertir en {}", tipo.nombre(), destino.nombre())));
        }
        for o in &origenes {
            if o.datos.tipo != tipo {
                return Err(no_permitido("todos los documentos deben ser del mismo tipo"));
            }
            if o.estado != Estado::Emitido {
                return Err(no_permitido(format!("el {} {} no está emitido", tipo.nombre(), o.numero_visible())));
            }
            if o.destino.is_some() {
                return Err(no_permitido(format!("el {} {} ya está convertido", tipo.nombre(), o.numero_visible())));
            }
            if o.datos.serie != primero.datos.serie {
                return Err(no_permitido("solo se convierten juntos documentos de la misma serie"));
            }
            if tipo != TipoDocumento::Tique && o.datos.tercero.id != primero.datos.tercero.id {
                return Err(no_permitido("todos los documentos deben ser del mismo cliente o proveedor"));
            }
        }

        let mut datos = DatosDocumento::nuevo(destino, opciones.fecha.unwrap_or_else(|| self.reloj.hoy()));
        datos.serie = opciones.serie.unwrap_or_else(|| primero.datos.serie.clone());
        datos.tercero = match (tipo, opciones.tercero) {
            (_, Some(tercero)) => self.completar_tercero(destino.lado(), tercero)?,
            (TipoDocumento::Tique, None) => return Err(validacion("tercero", "indica el cliente de la factura")),
            _ => primero.datos.tercero.clone(),
        };
        datos.condiciones = primero.datos.condiciones.clone();
        datos.forma_pago = primero.datos.forma_pago.clone();
        datos.agente_id = primero.datos.agente_id;
        datos.comision = primero.datos.comision;
        datos.epigrafe = primero.datos.epigrafe;
        datos.lineas = documento::lineas_de_conversion(&origenes, destino, !opciones.sin_cabeceras);
        if destino == TipoDocumento::Gasto {
            datos.referencia_externa = primero.datos.referencia_externa.clone();
        }
        let datos = self.preparar(datos, true)?;

        let mut nuevo = self.nuevo_documento(datos, Estado::Emitido)?;
        // Si todos los orígenes estaban cobrados (tiques, albaranes pagados), el destino también.
        if origenes.iter().all(|o| o.pendiente.is_zero()) {
            nuevo.datos.plazos.iter_mut().for_each(|p| p.pagado = true);
            nuevo.pendiente = Decimal::ZERO;
        }
        self.comprobar_reglas(None, Some(&nuevo))?;
        self.borrar_si_pagado(&mut nuevo)?;
        nuevo.origenes = origenes.iter().map(|o| o.id).collect();
        for o in &mut origenes {
            o.destino = Some(0);
        }
        let mut lote = vec![nuevo];
        lote.extend(origenes);
        self.guardar_con_registro(&mut lote)?;
        self.aplicar_efectos(&lote[0])?;
        Ok(lote.swap_remove(0))
    }

    /// *Operaciones → Facturar…*: convierte los documentos elegidos generando un documento por
    /// cliente o proveedor (los tiques, anónimos, van todos al tercero de `opciones`).
    /// Se validan todos los grupos antes de grabar ninguno.
    pub fn facturar(&self, ids: &[i64], destino: TipoDocumento, opciones: OpcionesConversion) -> Result<Vec<Documento>, ErrorApp> {
        if ids.is_empty() {
            return Err(validacion("origenes", "elige al menos un documento"));
        }
        // Clave del grupo: (id, NIF) del tercero; `None` para los tiques, que van todos juntos.
        type Clave = Option<(Option<i64>, String)>;
        let mut grupos: Vec<(Clave, Vec<i64>)> = Vec::new();
        for &id in ids {
            let d = self.obtener(id)?;
            let clave = (d.datos.tipo != TipoDocumento::Tique).then(|| (d.datos.tercero.id, d.datos.tercero.nif.clone()));
            match grupos.iter_mut().find(|(c, _)| *c == clave) {
                Some((_, ids)) => ids.push(id),
                None => grupos.push((clave, vec![id])),
            }
        }
        for (_, ids) in &grupos {
            self.comprobar_conversion(ids, destino, &opciones)?;
        }
        grupos.iter().map(|(_, ids)| self.convertir(ids, destino, opciones.clone())).collect()
    }

    /// Las mismas comprobaciones que [`Self::convertir`], sin grabar nada.
    fn comprobar_conversion(&self, ids: &[i64], destino: TipoDocumento, opciones: &OpcionesConversion) -> Result<(), ErrorApp> {
        let origenes = ids.iter().map(|&id| self.obtener(id)).collect::<Result<Vec<_>, _>>()?;
        let primero = &origenes[0];
        let tipo = primero.datos.tipo;
        if !tipo.conversiones().contains(&destino) {
            return Err(no_permitido(format!("un {} no se puede convertir en {}", tipo.nombre(), destino.nombre())));
        }
        if tipo == TipoDocumento::Tique && opciones.tercero.is_none() {
            return Err(validacion("tercero", "indica el cliente de la factura"));
        }
        for o in &origenes {
            if o.datos.tipo != tipo || o.estado != Estado::Emitido || o.destino.is_some() || o.datos.serie != primero.datos.serie {
                return Err(no_permitido(format!(
                    "el {} {} no se puede facturar con los demás (otro tipo o serie, no emitido o ya convertido)",
                    o.datos.tipo.nombre(),
                    o.numero_visible()
                )));
            }
        }
        Ok(())
    }

    /// Crea una factura rectificativa (serie R) de una factura emitida. Sin líneas la anula entera.
    pub fn rectificar(&self, id: i64, motivo: &str, lineas: Option<Vec<Linea>>) -> Result<Documento, ErrorApp> {
        let original = self.obtener(id)?;
        if original.datos.tipo != TipoDocumento::Factura || original.estado != Estado::Emitido {
            return Err(no_permitido("solo se rectifican facturas emitidas"));
        }
        if motivo.trim().is_empty() {
            return Err(validacion("motivo", "indica el motivo de la rectificación"));
        }
        let mut datos = DatosDocumento::nuevo(TipoDocumento::Factura, self.reloj.hoy());
        datos.serie = SERIE_RECTIFICATIVAS.into();
        datos.tercero = original.datos.tercero.clone();
        datos.condiciones = original.datos.condiciones.clone();
        datos.lineas = lineas.unwrap_or_else(|| documento::lineas_rectificativa_total(&original));
        datos.notas = format!("Rectifica la factura {} de {}", original.numero_visible(), original.datos.fecha.format("%d/%m/%Y"));
        let datos = self.preparar(datos, true)?;
        let mut doc = self.nuevo_documento(datos, Estado::Emitido)?;
        self.comprobar_reglas(None, Some(&doc))?;
        doc.rectifica = Some(original.id);
        doc.motivo = motivo.trim().to_string();
        self.guardar_con_registro(std::slice::from_mut(&mut doc))?;
        Ok(doc)
    }

    /// Marca o desmarca un plazo como cobrado/pagado (permitido aunque la factura esté emitida).
    /// Con la opción `borrar_plazos_pagados`, al pagar el último se borran todos los plazos.
    pub fn marcar_plazo(&self, id: i64, numero: u32, pagado: bool) -> Result<Documento, ErrorApp> {
        let doc = self.marcar_plazo_conservando(id, numero, pagado)?;
        self.borrar_plazos_pagados(doc)
    }

    /// Como [`Self::marcar_plazo`] pero sin borrar los plazos aunque queden todos pagados: para
    /// operaciones que quizá tengan que deshacer la marca (cobro con apunte bancario, remesas).
    /// Al terminar bien deben llamar a [`Self::borrar_plazos_pagados`].
    pub(crate) fn marcar_plazo_conservando(&self, id: i64, numero: u32, pagado: bool) -> Result<Documento, ErrorApp> {
        let mut doc = self.obtener(id)?;
        if doc.estado == Estado::Anulado {
            return Err(no_permitido("el documento está anulado"));
        }
        let plazo = doc
            .datos
            .plazos
            .iter_mut()
            .find(|p| p.numero == numero)
            .ok_or_else(|| validacion("numero", &format!("el documento no tiene el plazo {numero}")))?;
        plazo.pagado = pagado;
        doc.pendiente = plazos::pendiente(&doc.datos.plazos);
        self.documentos.guardar_documentos(std::slice::from_mut(&mut doc))?;
        Ok(doc)
    }

    /// Con la opción `borrar_plazos_pagados`, borra los plazos del documento si están todos
    /// pagados (se pierde el historial; el pendiente queda a cero).
    pub(crate) fn borrar_plazos_pagados(&self, mut doc: Documento) -> Result<Documento, ErrorApp> {
        if self.borrar_si_pagado(&mut doc)? {
            self.documentos.guardar_documentos(std::slice::from_mut(&mut doc))?;
        }
        Ok(doc)
    }

    /// Vacía los plazos de `doc` (sin guardar) si la opción está activa y están todos pagados.
    fn borrar_si_pagado(&self, doc: &mut Documento) -> Result<bool, ErrorApp> {
        let pagados = !doc.datos.plazos.is_empty() && doc.datos.plazos.iter().all(|p| p.pagado);
        if !pagados || !self.configuracion()?.borrar_plazos_pagados {
            return Ok(false);
        }
        doc.datos.plazos.clear();
        doc.pendiente = Decimal::ZERO;
        Ok(true)
    }

    /// Marca un pedido a proveedor como recibido (da entrada en el almacén).
    pub fn recibir_pedido(&self, id: i64, recibido: bool) -> Result<Documento, ErrorApp> {
        let mut doc = self.obtener(id)?;
        if doc.datos.tipo != TipoDocumento::PedidoProveedor {
            return Err(no_permitido("solo los pedidos a proveedor se marcan como recibidos"));
        }
        doc.modificable().map_err(no_permitido)?;
        doc.datos.recibido = recibido;
        self.comprobar_reglas(None, Some(&doc))?;
        self.documentos.guardar_documentos(std::slice::from_mut(&mut doc))?;
        self.aplicar_efectos(&doc)?;
        Ok(doc)
    }

    /// Guarda un documento histórico traído de otro programa (importación desde FactuCont) ya
    /// emitido, con su serie, ejercicio y número originales, y lo enlaza con los documentos de los
    /// que procede (`origenes`, que quedan convertidos).
    ///
    /// Decisión: **no genera registros Veri*factu** (son facturas ya expedidas, registradas o no en
    /// su día por el programa de origen) ni comprueba las reglas de documentos (límite de tiques,
    /// ejercicios cerrados), que se aplican a lo que se emite en Factora. La unicidad del número
    /// la garantiza quien importa (y la base de datos). Los totales se calculan con las reglas de
    /// Factora; si los plazos no suman el total, el último absorbe la diferencia.
    pub fn importar(&self, datos: DatosDocumento, ejercicio: i32, numero: u32, origenes: &[i64]) -> Result<Documento, ErrorApp> {
        let mut datos = datos.validar(false)?;
        let totales = calcular(&datos.lineas_calculo(), &datos.condiciones, self.recargos.as_ref());
        if datos.plazos.is_empty() {
            datos.plazos = plazos::generar(totales.total, datos.fecha, &forma_pago(&datos));
        }
        let diferencia = totales.total - datos.plazos.iter().map(|p| p.importe).sum::<Decimal>();
        if let Some(ultimo) = datos.plazos.last_mut() {
            ultimo.importe += diferencia;
        }
        let mut doc = Documento {
            id: 0,
            ejercicio,
            numero: Some(numero),
            estado: Estado::Emitido,
            pendiente: plazos::pendiente(&datos.plazos),
            totales,
            datos,
            origenes: Vec::new(),
            destino: None,
            rectifica: None,
            motivo: String::new(),
        };
        cuadrar_plazos(&doc)?;
        let mut origenes = origenes.iter().map(|&id| self.obtener(id)).collect::<Result<Vec<_>, _>>()?;
        doc.origenes = origenes.iter().map(|o| o.id).collect();
        for o in &mut origenes {
            o.destino = Some(0);
        }
        let mut lote = vec![doc];
        lote.extend(origenes);
        self.documentos.guardar_documentos(&mut lote)?;
        Ok(lote.swap_remove(0))
    }

    fn comprobar_reglas(&self, anterior: Option<&Documento>, nuevo: Option<&Documento>) -> Result<(), ErrorApp> {
        self.reglas.iter().try_for_each(|r| r.comprobar(anterior, nuevo))
    }

    fn aplicar_efectos(&self, documento: &Documento) -> Result<(), ErrorApp> {
        self.efectos.iter().try_for_each(|e| e.aplicar(documento))
    }

    fn empresa(&self) -> Result<factora_core::empresa::DatosEmpresa, ErrorApp> {
        self.empresa.obtener_empresa()?.ok_or(ErrorApp::NoEncontrado { entidad: "empresa", id: 0 })
    }

    /// Valida y completa los datos del tercero a partir de su ficha si solo viene el id: sus datos
    /// y, si el documento no los trae, el agente y la comisión del cliente (salvo en tiques, que
    /// no liquidan comisión) o el epígrafe habitual del proveedor en los gastos. Fija cómo se
    /// calcula la cuota de los tiques con IVA incluido según la configuración.
    fn preparar(&self, mut datos: DatosDocumento, para_emitir: bool) -> Result<DatosDocumento, ErrorApp> {
        if let Some(id) = datos.tercero.id.filter(|_| datos.tercero.nombre.trim().is_empty()) {
            let propuesta = match datos.tipo.lado() {
                Lado::Venta => self.propuesta_cliente(id)?,
                Lado::Compra => self.propuesta_proveedor(id)?,
            };
            datos.tercero = propuesta.tercero;
            if datos.agente_id.is_none() && datos.tipo != TipoDocumento::Tique && propuesta.agente_id.is_some() {
                datos.agente_id = propuesta.agente_id;
                datos.comision = propuesta.comision;
            }
            if datos.tipo == TipoDocumento::Gasto && datos.epigrafe.is_none() {
                datos.epigrafe = propuesta.epigrafe;
            }
        }
        datos.condiciones.cuota_sobre_base = datos.tipo == TipoDocumento::Tique
            && datos.condiciones.iva_incluido
            && !self.configuracion()?.ajustar_iva_tiques;
        Ok(datos.validar(para_emitir)?)
    }

    fn completar_tercero(&self, lado: Lado, tercero: Tercero) -> Result<Tercero, ErrorApp> {
        match (lado, tercero.id) {
            (Lado::Venta, Some(id)) if tercero.nombre.trim().is_empty() => Ok(self.propuesta_cliente(id)?.tercero),
            (Lado::Compra, Some(id)) if tercero.nombre.trim().is_empty() => Ok(self.propuesta_proveedor(id)?.tercero),
            _ => Ok(tercero),
        }
    }

    fn nuevo_documento(&self, mut datos: DatosDocumento, estado: Estado) -> Result<Documento, ErrorApp> {
        let ejercicio = datos.ejercicio();
        let numero = match estado {
            Estado::Emitido => Some(self.siguiente_numero(datos.tipo, &datos.serie, ejercicio)?),
            _ => None,
        };
        let totales = calcular(&datos.lineas_calculo(), &datos.condiciones, self.recargos.as_ref());
        if datos.plazos.is_empty() {
            datos.plazos = plazos::generar(totales.total, datos.fecha, &forma_pago(&datos));
            // Un tique al contado (efectivo, tarjeta…) se cobra en el acto.
            if datos.tipo == TipoDocumento::Tique && forma_pago(&datos).vencimientos.iter().all(|v| *v == Vencimiento::Dias(0)) {
                datos.plazos.iter_mut().for_each(|p| p.pagado = true);
            }
        }
        let doc = Documento {
            id: 0,
            ejercicio,
            numero,
            estado,
            pendiente: plazos::pendiente(&datos.plazos),
            totales,
            datos,
            origenes: Vec::new(),
            destino: None,
            rectifica: None,
            motivo: String::new(),
        };
        cuadrar_plazos(&doc)?;
        Ok(doc)
    }

    fn liberar_origenes(&self, doc: &Documento) -> Result<Vec<Documento>, ErrorApp> {
        doc.origenes
            .iter()
            .map(|&id| {
                let mut origen = self.obtener(id)?;
                origen.destino = None;
                Ok(origen)
            })
            .collect()
    }
}

/// Documento cobrado entero cuyos plazos se borraron (opción `borrar_plazos_pagados`): sin plazos
/// pero con importe y nada pendiente.
fn plazos_borrados(doc: &Documento) -> bool {
    doc.datos.plazos.is_empty() && !doc.totales.total.is_zero() && doc.pendiente.is_zero()
}

fn forma_pago(datos: &DatosDocumento) -> FormaPago {
    datos.forma_pago.clone().unwrap_or_else(FormaPago::contado)
}

/// Los plazos deben sumar el total del documento.
fn cuadrar_plazos(doc: &Documento) -> Result<(), ErrorApp> {
    let suma: Decimal = doc.datos.plazos.iter().map(|p: &Plazo| p.importe).sum();
    if suma == doc.totales.total {
        Ok(())
    } else {
        Err(validacion("plazos", &format!("los plazos suman {suma} y el total es {}", doc.totales.total)))
    }
}

fn no_permitido(mensaje: impl Into<String>) -> ErrorApp {
    ErrorApp::NoPermitido { mensaje: mensaje.into() }
}

fn validacion(campo: &'static str, mensaje: &str) -> ErrorApp {
    ErrorApp::Validacion { errores: vec![factora_core::validacion::ErrorCampo { campo, mensaje: mensaje.into() }] }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use factora_core::cliente::DatosCliente;
    use factora_core::empresa::DatosEmpresa;
    use rust_decimal_macros::dec;

    use super::*;
    use crate::pruebas::RepositoriosEnMemoria;
    use crate::{Aplicacion, RelojFijo};

    fn fecha(d: u32, m: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    /// Empresa ACME con el cliente 1 (que retiene) y reloj a 20/10/2026.
    fn app() -> Aplicacion {
        let repos = Arc::new(RepositoriosEnMemoria::default());
        repos
            .guardar_empresa(&DatosEmpresa {
                codigo: "00001".into(),
                nombre: "ACME".into(),
                nif: "12345671F".into(),
                ejercicio: 2026,
                ..Default::default()
            })
            .unwrap();
        let app = Aplicacion::con_reloj(repos, Arc::new(RelojFijo(fecha(20, 10))));
        app.clientes
            .crear(DatosCliente { nombre: "Cliente 1".into(), nif: "75546719E".into(), retiene: true, ..Default::default() })
            .unwrap();
        app
    }

    fn linea(articulo: Option<i64>, cantidad: Decimal, precio: Decimal) -> Linea {
        Linea { articulo_id: articulo, descripcion: "Tornillo".into(), cantidad, precio, iva: dec!(21), ..Default::default() }
    }

    fn datos(tipo: TipoDocumento, lineas: Vec<Linea>) -> DatosDocumento {
        let mut d = DatosDocumento::nuevo(tipo, fecha(20, 10));
        d.tercero.id = Some(1);
        d.lineas = lineas;
        d
    }

    #[test]
    fn rellena_el_tercero_desde_la_ficha_y_numera_por_serie() {
        let app = app();
        let f1 = app.documentos.crear(datos(TipoDocumento::Factura, vec![linea(None, dec!(1), dec!(100))]), true).unwrap();
        assert_eq!(f1.datos.tercero.nombre, "Cliente 1");
        assert_eq!(f1.numero_visible(), "2600001");
        let f2 = app.documentos.crear(datos(TipoDocumento::Factura, vec![linea(None, dec!(1), dec!(10))]), true).unwrap();
        assert_eq!(f2.numero, Some(2));
        let serie_b = DatosDocumento { serie: "b".into(), ..datos(TipoDocumento::Factura, vec![linea(None, dec!(1), dec!(10))]) };
        assert_eq!(app.documentos.crear(serie_b, true).unwrap().numero_visible(), "B/2600001");
        let albaran = app.documentos.crear(datos(TipoDocumento::Albaran, vec![linea(None, dec!(1), dec!(10))]), false).unwrap();
        assert_eq!((albaran.numero, albaran.estado), (Some(1), Estado::Emitido), "solo facturas y tiques admiten borrador");
    }

    #[test]
    fn propuesta_de_cliente_trae_la_retencion_de_la_empresa() {
        let p = app().documentos.propuesta_cliente(1).unwrap();
        assert_eq!(p.condiciones.retencion, dec!(15));
        assert_eq!(p.tercero.nif, "75546719E");
        assert_eq!((p.tarifa, p.agente_id, p.descuento), (1, None, dec!(0)));
    }

    #[test]
    fn propuesta_de_cliente_trae_su_agente_tarifa_y_descuento() {
        let app = app();
        let agente = app
            .agentes
            .crear(factora_core::agente::DatosAgente { nombre: "Ana".into(), comision: dec!(5), ..Default::default() })
            .unwrap();
        let c = app
            .clientes
            .crear(DatosCliente {
                nombre: "Mayorista".into(),
                nif: "B12345674".into(),
                tarifa: 3,
                agente_id: Some(agente.id),
                comision: dec!(4),
                descuento: dec!(7.5),
                ..Default::default()
            })
            .unwrap();
        let p = app.documentos.propuesta_cliente(c.id).unwrap();
        assert_eq!((p.agente_id, p.comision, p.tarifa, p.descuento), (Some(agente.id), dec!(4), 3, dec!(7.5)));
        assert_eq!(p.epigrafe, None);

        // Un documento que solo trae el id del cliente hereda su agente; uno que trae el suyo, no.
        let mut d = datos(TipoDocumento::Factura, vec![linea(None, dec!(1), dec!(100))]);
        d.tercero.id = Some(c.id);
        let f = app.documentos.crear(d.clone(), true).unwrap();
        assert_eq!((f.datos.agente_id, f.datos.comision), (Some(agente.id), dec!(4)));
        let otro = app.agentes.crear(factora_core::agente::DatosAgente { nombre: "Luis".into(), ..Default::default() }).unwrap();
        d.agente_id = Some(otro.id);
        assert_eq!(app.documentos.crear(d.clone(), true).unwrap().datos.agente_id, Some(otro.id));
        d.agente_id = None;
        d.tipo = TipoDocumento::Tique;
        assert_eq!(app.documentos.crear(d, true).unwrap().datos.agente_id, None, "los tiques no llevan agente");
    }

    #[test]
    fn borrador_editable_y_emitida_inmutable() {
        let app = app();
        let b = app.documentos.crear(datos(TipoDocumento::Factura, vec![]), false).unwrap();
        assert_eq!((b.numero, b.estado), (None, Estado::Borrador));
        let b = app.documentos.actualizar(b.id, datos(TipoDocumento::Factura, vec![linea(None, dec!(2), dec!(50))])).unwrap();
        assert_eq!(b.totales.total, dec!(121.00));
        let f = app.documentos.emitir(b.id).unwrap();
        assert_eq!(f.numero, Some(1));
        assert!(matches!(app.documentos.actualizar(f.id, datos(TipoDocumento::Factura, vec![])), Err(ErrorApp::NoPermitido { .. })));
        assert!(matches!(app.documentos.borrar(f.id), Err(ErrorApp::NoPermitido { .. })));
        assert!(matches!(app.documentos.emitir(f.id), Err(ErrorApp::NoPermitido { .. })));
    }

    #[test]
    fn la_serie_r_es_solo_para_rectificativas() {
        let d = DatosDocumento { serie: "R".into(), ..datos(TipoDocumento::Factura, vec![linea(None, dec!(1), dec!(1))]) };
        assert!(matches!(app().documentos.crear(d, true), Err(ErrorApp::NoPermitido { .. })));
    }

    #[test]
    fn facturar_albaranes_agrupa_y_bloquea_los_origenes() {
        let app = app();
        let a1 = app.documentos.crear(datos(TipoDocumento::Albaran, vec![linea(None, dec!(380), dec!(0.09))]), true).unwrap();
        let a2 = app.documentos.crear(datos(TipoDocumento::Albaran, vec![linea(Some(10), dec!(10), dec!(10))]), true).unwrap();
        assert_eq!(a2.movimientos_stock(), [(10, dec!(-10))]);

        let f = app.documentos.convertir(&[a2.id, a1.id], TipoDocumento::Factura, OpcionesConversion::default()).unwrap();
        assert_eq!(f.totales.base_imponible, dec!(134.20));
        assert_eq!(f.pendiente, f.totales.total, "los albaranes no estaban cobrados");
        assert_eq!(f.origenes, [a1.id, a2.id]);
        assert!(f.movimientos_stock().is_empty(), "el albarán ya dio de baja las existencias");
        assert_eq!(f.datos.lineas[0].descripcion, "===== albarán nº 2600001 de 20/10/2026 =====");
        assert_eq!(app.documentos.obtener(a1.id).unwrap().destino, Some(f.id));
        assert!(app.documentos.actualizar(a1.id, datos(TipoDocumento::Albaran, vec![])).is_err());
        let otra = app.documentos.convertir(&[a1.id], TipoDocumento::Factura, OpcionesConversion::default());
        assert!(matches!(otra, Err(ErrorApp::NoPermitido { .. })));

        let sin_facturar = app.documentos.listar(&FiltroDocumentos { sin_convertir: true, ..FiltroDocumentos::de(TipoDocumento::Albaran) });
        assert!(sin_facturar.unwrap().is_empty());
    }

    #[test]
    fn conversiones_no_validas() {
        let app = app();
        let f = app.documentos.crear(datos(TipoDocumento::Factura, vec![linea(None, dec!(1), dec!(1))]), true).unwrap();
        assert!(matches!(app.documentos.convertir(&[f.id], TipoDocumento::Albaran, OpcionesConversion::default()), Err(ErrorApp::NoPermitido { .. })));
        let a = app.documentos.crear(datos(TipoDocumento::Albaran, vec![linea(None, dec!(1), dec!(1))]), true).unwrap();
        let p = app.documentos.crear(datos(TipoDocumento::Presupuesto, vec![linea(None, dec!(1), dec!(1))]), true).unwrap();
        assert!(app.documentos.convertir(&[a.id, p.id], TipoDocumento::Factura, OpcionesConversion::default()).is_err());
        assert!(matches!(app.documentos.convertir(&[], TipoDocumento::Factura, OpcionesConversion::default()), Err(ErrorApp::Validacion { .. })));
    }

    #[test]
    fn tiques_anonimos_se_facturan_a_un_cliente() {
        let app = app();
        let mut t = DatosDocumento::nuevo(TipoDocumento::Tique, fecha(20, 10));
        t.lineas = vec![linea(Some(10), dec!(2), dec!(5))];
        let t = app.documentos.crear(t, true).unwrap();
        assert_eq!(t.pendiente, dec!(0), "el tique al contado se cobra en el acto");
        assert!(app.documentos.convertir(&[t.id], TipoDocumento::Factura, OpcionesConversion::default()).is_err());
        let opciones = OpcionesConversion { tercero: Some(Tercero { id: Some(1), ..Default::default() }), ..Default::default() };
        let f = app.documentos.convertir(&[t.id], TipoDocumento::Factura, opciones).unwrap();
        assert_eq!(f.datos.tercero.nombre, "Cliente 1");
        assert_eq!(f.pendiente, dec!(0), "el tique ya estaba cobrado");
        assert!(f.movimientos_stock().is_empty());
    }

    #[test]
    fn tique_con_tarjeta_tambien_se_cobra_en_el_acto() {
        let app = app();
        let mut t = DatosDocumento::nuevo(TipoDocumento::Tique, fecha(20, 10));
        t.lineas = vec![linea(None, dec!(1), dec!(5))];
        t.forma_pago = Some(FormaPago { nombre: "Tarjeta".into(), vencimientos: vec![Vencimiento::Dias(0)] });
        assert_eq!(app.documentos.crear(t, true).unwrap().pendiente, dec!(0));
    }

    #[test]
    fn facturar_genera_una_factura_por_cliente() {
        let app = app();
        app.clientes.crear(DatosCliente { nombre: "Cliente 2".into(), nif: "B12345674".into(), ..Default::default() }).unwrap();
        let a1 = app.documentos.crear(datos(TipoDocumento::Albaran, vec![linea(None, dec!(1), dec!(10))]), true).unwrap();
        let mut d2 = datos(TipoDocumento::Albaran, vec![linea(None, dec!(1), dec!(20))]);
        d2.tercero.id = Some(2);
        let a2 = app.documentos.crear(d2, true).unwrap();
        let a3 = app.documentos.crear(datos(TipoDocumento::Albaran, vec![linea(None, dec!(1), dec!(30))]), true).unwrap();

        let facturas = app.documentos.facturar(&[a1.id, a2.id, a3.id], TipoDocumento::Factura, OpcionesConversion::default()).unwrap();
        assert_eq!(facturas.len(), 2);
        assert_eq!(facturas[0].origenes, [a1.id, a3.id]);
        assert_eq!(facturas[1].datos.tercero.nombre, "Cliente 2");
        assert_eq!(facturas.iter().map(|f| f.numero).collect::<Vec<_>>(), [Some(1), Some(2)]);

        // Si un grupo no se puede convertir no se graba ninguno.
        let a4 = app.documentos.crear(datos(TipoDocumento::Albaran, vec![linea(None, dec!(1), dec!(1))]), true).unwrap();
        assert!(app.documentos.facturar(&[a4.id, a2.id], TipoDocumento::Factura, OpcionesConversion::default()).is_err());
        assert_eq!(app.documentos.obtener(a4.id).unwrap().destino, None);
        let t = app.documentos.crear(DatosDocumento { lineas: vec![linea(None, dec!(1), dec!(1))], ..DatosDocumento::nuevo(TipoDocumento::Tique, fecha(20, 10)) }, true).unwrap();
        assert!(matches!(app.documentos.facturar(&[t.id], TipoDocumento::Factura, OpcionesConversion::default()), Err(ErrorApp::Validacion { .. })));
    }

    #[test]
    fn listar_calcula_situacion_y_filtra_vencidos() {
        let app = app();
        let mut d = datos(TipoDocumento::Factura, vec![linea(None, dec!(1), dec!(100))]);
        d.fecha = fecha(1, 8);
        d.forma_pago = Some(FormaPago::a_meses("30 días", &[1]));
        let vencida = app.documentos.crear(d, true).unwrap();
        let al_dia = app.documentos.crear(datos(TipoDocumento::Factura, vec![linea(None, dec!(1), dec!(10))]), true).unwrap();
        let r = app.documentos.rectificar(al_dia.id, "Error", None).unwrap();

        let lista = app.documentos.listar(&FiltroDocumentos::de(TipoDocumento::Factura)).unwrap();
        let situacion = |id: i64| lista.iter().find(|r| r.id == id).unwrap().situacion;
        assert_eq!(situacion(vencida.id), Situacion::Vencido);
        assert_eq!(situacion(al_dia.id), Situacion::Rectificado);
        assert_eq!(situacion(r.id), Situacion::Pendiente);
        let vencidas = app.documentos.listar(&FiltroDocumentos { vencidos: true, ..Default::default() }).unwrap();
        assert_eq!(vencidas.iter().map(|r| r.id).collect::<Vec<_>>(), [vencida.id]);
        assert!(app.documentos.acciones(vencida.id).unwrap().rectificar);
    }

    #[test]
    fn presupuesto_a_factura_y_pedido_a_gasto_mueven_existencias() {
        let app = app();
        let p = app.documentos.crear(datos(TipoDocumento::Presupuesto, vec![linea(Some(10), dec!(3), dec!(5))]), true).unwrap();
        assert!(p.movimientos_stock().is_empty());
        let f = app.documentos.convertir(&[p.id], TipoDocumento::Factura, OpcionesConversion::default()).unwrap();
        assert_eq!(f.movimientos_stock(), [(10, dec!(-3))]);

        let mut pedido = datos(TipoDocumento::PedidoProveedor, vec![linea(Some(10), dec!(100), dec!(0.89))]);
        pedido.tercero = Tercero { nombre: "Proveedor".into(), nif: "B12345674".into(), ..Default::default() };
        pedido.referencia_externa = "FP-77".into();
        let pedido = app.documentos.crear(pedido, true).unwrap();
        let gasto = app.documentos.convertir(&[pedido.id], TipoDocumento::Gasto, OpcionesConversion::default()).unwrap();
        assert_eq!(gasto.movimientos_stock(), [(10, dec!(100))], "el pedido no se había recibido");
        assert_eq!(gasto.datos.referencia_externa, "FP-77");
    }

    #[test]
    fn borrar_o_anular_la_factura_libera_los_albaranes() {
        let app = app();
        let a = app.documentos.crear(datos(TipoDocumento::Albaran, vec![linea(None, dec!(1), dec!(10))]), true).unwrap();
        let f = app.documentos.convertir(&[a.id], TipoDocumento::Factura, OpcionesConversion::default()).unwrap();
        assert!(matches!(app.documentos.anular(f.id, " "), Err(ErrorApp::Validacion { .. })));
        let anulada = app.documentos.anular(f.id, "Error en el cliente").unwrap();
        assert_eq!((anulada.estado, anulada.pendiente), (Estado::Anulado, dec!(0)));
        assert_eq!(app.documentos.obtener(a.id).unwrap().destino, None);

        let refacturada = app.documentos.convertir(&[a.id], TipoDocumento::Factura, OpcionesConversion::default()).unwrap();
        assert!(app.documentos.borrar(refacturada.id).is_err(), "una factura emitida no se borra");
    }

    #[test]
    fn borrar_un_borrador_convertido_libera_sus_origenes() {
        let app = app();
        let a = app.documentos.crear(datos(TipoDocumento::Albaran, vec![linea(None, dec!(1), dec!(10))]), true).unwrap();
        let p = app.documentos.crear(datos(TipoDocumento::Presupuesto, vec![linea(None, dec!(1), dec!(10))]), true).unwrap();
        let a2 = app.documentos.convertir(&[p.id], TipoDocumento::Albaran, OpcionesConversion::default()).unwrap();
        app.documentos.borrar(a2.id).unwrap();
        assert_eq!(app.documentos.obtener(p.id).unwrap().destino, None);
        app.documentos.borrar(a.id).unwrap();
        assert!(matches!(app.documentos.obtener(a.id), Err(ErrorApp::NoEncontrado { .. })));
    }

    #[test]
    fn rectificativa_total_en_serie_r() {
        let app = app();
        let f = app.documentos.crear(datos(TipoDocumento::Factura, vec![linea(Some(10), dec!(3), dec!(10))]), true).unwrap();
        let r = app.documentos.rectificar(f.id, "Devolución", None).unwrap();
        assert_eq!(r.numero_visible(), "R/2600001");
        assert_eq!(r.rectifica, Some(f.id));
        assert_eq!(r.totales.total, dec!(-36.30));
        assert_eq!(r.movimientos_stock(), [(10, dec!(3))], "la devolución vuelve al almacén");
        assert!(r.datos.notas.contains("2600001"));
        assert!(app.documentos.rectificar(r.id, "x", None).is_ok(), "una rectificativa también es una factura emitida");
        let a = app.documentos.crear(datos(TipoDocumento::Albaran, vec![linea(None, dec!(1), dec!(1))]), true).unwrap();
        assert!(app.documentos.rectificar(a.id, "x", None).is_err());
    }

    #[test]
    fn plazos_y_cobros() {
        let app = app();
        let mut d = datos(TipoDocumento::Factura, vec![linea(None, dec!(1), dec!(100))]);
        d.forma_pago = Some(FormaPago::a_meses("30/60/90 días", &[1, 2, 3]));
        let f = app.documentos.crear(d, true).unwrap();
        assert_eq!(f.datos.plazos.iter().map(|p| p.importe).collect::<Vec<_>>(), [dec!(40.33), dec!(40.33), dec!(40.34)]);
        assert_eq!(f.pendiente, dec!(121.00));
        let f = app.documentos.marcar_plazo(f.id, 1, true).unwrap();
        assert_eq!(f.pendiente, dec!(80.67));
        assert!(app.documentos.marcar_plazo(f.id, 9, true).is_err());
        let pendientes = app.documentos.listar(&FiltroDocumentos { pendientes: true, ..Default::default() }).unwrap();
        assert_eq!(pendientes.len(), 1);
    }

    #[test]
    fn modificar_conserva_plazos_pagados_y_rechaza_plazos_descuadrados() {
        let app = app();
        let mut d = datos(TipoDocumento::Albaran, vec![linea(None, dec!(1), dec!(100))]);
        d.forma_pago = Some(FormaPago::a_meses("30/60", &[1, 2]));
        let a = app.documentos.crear(d.clone(), true).unwrap();
        app.documentos.marcar_plazo(a.id, 1, true).unwrap();
        d.lineas = vec![linea(None, dec!(2), dec!(100))];
        let a = app.documentos.actualizar(a.id, d.clone()).unwrap();
        let resumen: Vec<_> = a.datos.plazos.iter().map(|p| (p.numero, p.importe, p.pagado)).collect();
        assert_eq!(resumen, [(1, dec!(60.50), true), (2, dec!(90.75), false), (3, dec!(90.75), false)]);
        d.plazos = vec![a.datos.plazos[0].clone()];
        assert!(matches!(app.documentos.actualizar(a.id, d), Err(ErrorApp::Validacion { .. })));
    }

    #[test]
    fn pedido_recibido_da_entrada() {
        let app = app();
        let mut d = datos(TipoDocumento::PedidoProveedor, vec![linea(Some(10), dec!(5), dec!(1))]);
        d.tercero = Tercero { nombre: "Proveedor".into(), ..Default::default() };
        let p = app.documentos.crear(d, true).unwrap();
        assert!(p.movimientos_stock().is_empty());
        assert_eq!(app.documentos.recibir_pedido(p.id, true).unwrap().movimientos_stock(), [(10, dec!(5))]);
        let f = app.documentos.crear(datos(TipoDocumento::Factura, vec![linea(None, dec!(1), dec!(1))]), true).unwrap();
        assert!(app.documentos.recibir_pedido(f.id, true).is_err());
    }

    #[test]
    fn propuesta_de_proveedor_y_gasto_con_sus_datos() {
        let app = app();
        let mut empresa = app.empresa.obtener().unwrap();
        empresa.recargo_equivalencia = true;
        app.empresa.actualizar(empresa).unwrap();
        let p = app
            .proveedores
            .crear(factora_core::proveedor::DatosProveedor {
                nombre: "Suministros Sur".into(),
                nif: "B12345674".into(),
                retencion: dec!(15),
                epigrafe: Some(2),
                ..Default::default()
            })
            .unwrap();
        let propuesta = app.documentos.propuesta_proveedor(p.id).unwrap();
        assert_eq!((propuesta.epigrafe, propuesta.tarifa), (Some(2), 0), "epígrafe habitual y precio de compra");
        assert_eq!((propuesta.tercero.nif.as_str(), propuesta.condiciones.retencion), ("B12345674", dec!(15)));
        assert!(propuesta.condiciones.recargo_equivalencia, "la empresa está en recargo");
        assert!(matches!(app.documentos.propuesta_proveedor(99), Err(ErrorApp::NoEncontrado { .. })));

        let mut gasto = datos(TipoDocumento::Gasto, vec![linea(None, dec!(1), dec!(10))]);
        gasto.tercero.id = Some(p.id);
        gasto.referencia_externa = "FS-1".into();
        let g = app.documentos.crear(gasto, true).unwrap();
        assert_eq!((g.datos.tercero.nombre.as_str(), g.datos.epigrafe), ("Suministros Sur", Some(2)), "con su epígrafe habitual");
    }

    #[test]
    fn propuesta_de_linea_con_la_tarifa_del_articulo() {
        let app = app();
        let mut d = factora_core::articulo::DatosArticulo {
            codigo: "TOR6".into(),
            descripcion: "Tornillo".into(),
            precio_compra: dec!(10.00),
            iva: dec!(10),
            descuento: dec!(5),
            ..Default::default()
        };
        d.tarifas[1].precio = dec!(22.00);
        let a = app.articulos.crear(d).unwrap();
        let l = app.documentos.propuesta_linea(a.id, 2, false).unwrap();
        assert_eq!((l.articulo_id, l.codigo.as_str(), l.precio, l.iva, l.descuento), (Some(a.id), "TOR6", dec!(22.00), dec!(10), dec!(5)));
        assert_eq!(app.documentos.propuesta_linea(a.id, 2, true).unwrap().precio, dec!(24.200));
        assert_eq!(app.documentos.propuesta_linea(a.id, 0, false).unwrap().precio, dec!(10.00));
        assert!(matches!(app.documentos.propuesta_linea(a.id, 5, false), Err(ErrorApp::Validacion { .. })));
        assert!(matches!(app.documentos.propuesta_linea(99, 1, false), Err(ErrorApp::NoEncontrado { .. })));
    }

    #[test]
    fn importar_historicos_conserva_el_numero_y_no_registra_en_verifactu() {
        let app = app();
        let albaran = app.documentos.importar(datos(TipoDocumento::Albaran, vec![linea(None, dec!(1), dec!(10))]), 2025, 7, &[]).unwrap();
        assert_eq!((albaran.numero_visible(), albaran.estado), ("2500007".to_string(), Estado::Emitido));

        let mut f = DatosDocumento { serie: "R".into(), ..datos(TipoDocumento::Factura, vec![linea(None, dec!(1), dec!(100))]) };
        f.tercero.nombre = "Cliente 1".into();
        // Plazos de FactuCont que no suman el total de Factora: el último absorbe la diferencia.
        f.plazos = vec![
            Plazo { numero: 1, vencimiento: fecha(20, 10), importe: dec!(60), pagado: true },
            Plazo { numero: 2, vencimiento: fecha(20, 11), importe: dec!(60), pagado: false },
        ];
        let factura = app.documentos.importar(f, 2025, 42, &[albaran.id]).unwrap();
        assert_eq!(factura.numero_visible(), "R/2500042", "la serie R se admite al importar");
        assert_eq!(factura.datos.plazos[1].importe, dec!(61.00));
        assert_eq!(factura.pendiente, dec!(61.00));
        assert_eq!(factura.origenes, [albaran.id]);
        assert_eq!(app.documentos.obtener(albaran.id).unwrap().destino, Some(factura.id));
        assert!(app.verifactu.registros(None, None).unwrap().is_empty(), "las facturas históricas no se registran");
        assert!(factura.modificable().is_err(), "entra como emitida");

        let sin_plazos = app.documentos.importar(datos(TipoDocumento::Factura, vec![linea(None, dec!(1), dec!(10))]), 2025, 43, &[]).unwrap();
        assert_eq!((sin_plazos.datos.plazos.len(), sin_plazos.pendiente), (1, dec!(12.10)));
        assert!(app.documentos.importar(datos(TipoDocumento::Factura, vec![]), 2025, 44, &[999]).is_err());
    }
}
