//! Almacén de certificados electrónicos de Factora, común a todas las empresas (una asesoría
//! guarda los de sus clientes). Cada empresa elige el suyo en su configuración.
//!
//! El fichero PKCS#12 se guarda tal cual, cifrado con su contraseña; la contraseña solo se
//! recuerda si el usuario lo pide y entonces la guarda el llavero del sistema, nunca Factora.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use factora_core::certificado::{DatosCertificado, EstadoCertificado, ResumenCaducidades, resumir_caducidades};
use factora_core::empresa::ResumenEmpresa;
use factora_core::validacion::ErrorCampo;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::error::{ErrorApp, ErrorRepositorio};
use crate::reloj::Reloj;

/// Certificado con su clave privada, listo para firmar o autenticarse. No se serializa.
pub struct Identidad {
    pub datos: DatosCertificado,
    /// Clave privada en PKCS#8 (DER).
    pub clave_privada: Zeroizing<Vec<u8>>,
    /// Certificado del titular (DER) seguido de los de las autoridades que lo acompañan.
    pub cadena: Vec<Vec<u8>>,
}

/// Por qué no se pudo leer un PKCS#12.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorLectura {
    ClaveIncorrecta,
    /// El fichero no es un PKCS#12 o usa algo que no se sabe leer.
    Formato(String),
}

/// Puerto: lectura de ficheros PKCS#12 (.p12, .pfx).
pub trait LectorCertificados: Send + Sync {
    fn leer(&self, pkcs12: &[u8], clave: &str) -> Result<Identidad, ErrorLectura>;
}

/// Índice «huella del certificado → códigos de las empresas que lo tienen elegido».
pub type IndiceUsos = BTreeMap<String, BTreeSet<String>>;

/// Puerto: dónde se guardan los ficheros y sus datos públicos.
pub trait ArchivoCertificados: Send + Sync {
    fn guardar(&self, datos: &DatosCertificado, pkcs12: &[u8]) -> Result<(), ErrorRepositorio>;
    fn listar(&self) -> Result<Vec<DatosCertificado>, ErrorRepositorio>;
    fn pkcs12(&self, huella: &str) -> Result<Option<Vec<u8>>, ErrorRepositorio>;
    fn borrar(&self, huella: &str) -> Result<bool, ErrorRepositorio>;
    /// Índice de uso por las empresas; `None` si todavía no se ha construido.
    fn leer_usos(&self) -> Result<Option<IndiceUsos>, ErrorRepositorio>;
    fn guardar_usos(&self, usos: &IndiceUsos) -> Result<(), ErrorRepositorio>;
}

/// Puerto: custodia de las contraseñas (llavero del sistema).
pub trait CustodioClaves: Send + Sync {
    /// Hay un llavero donde guardar contraseñas.
    fn disponible(&self) -> bool;
    fn guardar(&self, huella: &str, clave: &str) -> Result<(), String>;
    fn leer(&self, huella: &str) -> Option<Zeroizing<String>>;
    fn borrar(&self, huella: &str);
}

/// Sin llavero: la contraseña se pide cada vez.
pub struct SinCustodio;

impl CustodioClaves for SinCustodio {
    fn disponible(&self) -> bool {
        false
    }
    fn guardar(&self, _: &str, _: &str) -> Result<(), String> {
        Err("no hay un llavero del sistema donde guardar la contraseña".into())
    }
    fn leer(&self, _: &str) -> Option<Zeroizing<String>> {
        None
    }
    fn borrar(&self, _: &str) {}
}

/// Certificado del almacén con su situación de hoy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResumenCertificado {
    #[serde(flatten)]
    pub datos: DatosCertificado,
    pub estado: EstadoCertificado,
    /// La contraseña está en el llavero: se puede usar sin pedirla.
    pub clave_guardada: bool,
}

/// Empresas que usan un certificado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct UsoCertificado {
    pub huella: String,
    pub empresas: Vec<ResumenEmpresa>,
}

/// Un fichero .p12/.pfx leído de una carpeta, listo para importar.
pub struct FicheroPorImportar {
    /// Ruta del fichero (identifica la fila en el informe).
    pub ruta: String,
    pub contenido: Vec<u8>,
}

/// Qué pasó con un fichero al importar una carpeta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum SituacionFichero {
    Importado,
    /// El certificado ya estaba en el almacén: no se toca.
    YaEstaba,
    /// La contraseña común no abre este fichero: hay que pedir la suya.
    ClaveIncorrecta,
    /// No es un PKCS#12 que se sepa leer.
    Ilegible,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResultadoFichero {
    pub ruta: String,
    pub situacion: SituacionFichero,
    pub huella: Option<String>,
    pub titular: Option<String>,
    /// Por qué no se pudo leer (solo en `ilegible`).
    pub motivo: Option<String>,
}

/// Informe final de importar una carpeta.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct InformeCarpeta {
    pub importados: usize,
    pub ya_estaban: usize,
    pub clave_incorrecta: usize,
    pub ilegibles: usize,
    pub ficheros: Vec<ResultadoFichero>,
}

/// Qué hacer con varios certificados a la vez.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum AccionEnBloque {
    /// Quitarlos del almacén y olvidar sus contraseñas.
    Eliminar,
    /// Quitar sus contraseñas del llavero (se pedirán al usarlos).
    OlvidarClaves,
    /// Abrirlos con la contraseña recordada y mirar que se puedan usar hoy.
    Comprobar,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FalloEnBloque {
    pub huella: String,
    pub titular: String,
    pub motivo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResultadoEnBloque {
    pub accion: AccionEnBloque,
    /// Los que salieron bien.
    pub correctos: usize,
    /// Los que no tenían nada que hacer (p. ej. «olvidar» o «comprobar» sin contraseña recordada).
    pub omitidos: usize,
    pub fallidos: Vec<FalloEnBloque>,
}

#[derive(Clone)]
pub struct GestorCertificados {
    lector: Arc<dyn LectorCertificados>,
    archivo: Arc<dyn ArchivoCertificados>,
    custodio: Arc<dyn CustodioClaves>,
    reloj: Arc<dyn Reloj>,
    /// Serializa las lecturas-modificaciones del índice de uso.
    usos: Arc<Mutex<()>>,
}

impl GestorCertificados {
    pub fn new(
        lector: Arc<dyn LectorCertificados>,
        archivo: Arc<dyn ArchivoCertificados>,
        custodio: Arc<dyn CustodioClaves>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self { lector, archivo, custodio, reloj, usos: Arc::new(Mutex::new(())) }
    }

    /// Se pueden recordar contraseñas.
    pub fn llavero_disponible(&self) -> bool {
        self.custodio.disponible()
    }

    pub fn listar(&self) -> Result<Vec<ResumenCertificado>, ErrorApp> {
        let mut lista: Vec<_> = self.archivo.listar()?.into_iter().map(|d| self.resumir(d)).collect();
        lista.sort_by(|a, b| a.datos.titular.cmp(&b.datos.titular).then(b.datos.valido_hasta.cmp(&a.datos.valido_hasta)));
        Ok(lista)
    }

    /// Cuántos certificados caducaron o caducan pronto, para el aviso permanente. Solo lee los
    /// datos públicos: no consulta el llavero, así que es barato aunque haya cientos.
    pub fn resumen_caducidades(&self) -> Result<ResumenCaducidades, ErrorApp> {
        Ok(resumir_caducidades(&self.archivo.listar()?, self.reloj.hoy()))
    }

    /// Certificados que puede usar la empresa con ese NIF.
    pub fn para_nif(&self, nif: &str) -> Result<Vec<ResumenCertificado>, ErrorApp> {
        Ok(self.listar()?.into_iter().filter(|c| c.datos.sirve_para(nif)).collect())
    }

    pub fn obtener(&self, huella: &str) -> Result<ResumenCertificado, ErrorApp> {
        let huella = huella.trim().to_lowercase();
        self.archivo
            .listar()?
            .into_iter()
            .find(|d| d.huella == huella)
            .map(|d| self.resumir(d))
            .ok_or_else(no_encontrado)
    }

    /// Comprueba la contraseña y guarda el fichero. Si ya estaba, solo actualiza la contraseña
    /// recordada. Un certificado caducado se admite (para consultar), pero no se podrá usar.
    pub fn importar(&self, pkcs12: &[u8], clave: &str, recordar_clave: bool) -> Result<ResumenCertificado, ErrorApp> {
        let identidad = self.lector.leer(pkcs12, clave).map_err(error_lectura)?;
        let datos = identidad.datos;
        self.archivo.guardar(&datos, pkcs12)?;
        if recordar_clave {
            self.custodio.guardar(&datos.huella, clave).map_err(|mensaje| ErrorApp::NoPermitido { mensaje })?;
        } else {
            self.custodio.borrar(&datos.huella);
        }
        Ok(self.resumir(datos))
    }

    /// Importa todos los ficheros probando una misma contraseña. No falla por un fichero malo:
    /// cada uno queda en el informe como importado, ya estaba, contraseña incorrecta o ilegible.
    /// Los que ya estaban no se tocan (ni su contraseña recordada).
    pub fn importar_varios(&self, ficheros: &[FicheroPorImportar], clave: &str, recordar_clave: bool) -> Result<InformeCarpeta, ErrorApp> {
        if recordar_clave && !self.custodio.disponible() {
            return Err(ErrorApp::NoPermitido { mensaje: "no hay un llavero del sistema donde guardar la contraseña".into() });
        }
        let mut existentes: BTreeSet<String> = self.archivo.listar()?.into_iter().map(|d| d.huella).collect();
        let mut informe = InformeCarpeta::default();
        for f in ficheros {
            let mut resultado = ResultadoFichero { ruta: f.ruta.clone(), situacion: SituacionFichero::Ilegible, huella: None, titular: None, motivo: None };
            match self.lector.leer(&f.contenido, clave) {
                Err(ErrorLectura::ClaveIncorrecta) => {
                    resultado.situacion = SituacionFichero::ClaveIncorrecta;
                    informe.clave_incorrecta += 1;
                }
                Err(ErrorLectura::Formato(motivo)) => {
                    resultado.motivo = Some(motivo);
                    informe.ilegibles += 1;
                }
                Ok(identidad) => {
                    let datos = identidad.datos;
                    resultado.huella = Some(datos.huella.clone());
                    resultado.titular = Some(datos.titular.clone());
                    if existentes.contains(&datos.huella) {
                        resultado.situacion = SituacionFichero::YaEstaba;
                        informe.ya_estaban += 1;
                    } else {
                        self.archivo.guardar(&datos, &f.contenido)?;
                        if recordar_clave {
                            self.custodio.guardar(&datos.huella, clave).map_err(|mensaje| ErrorApp::NoPermitido { mensaje })?;
                        }
                        existentes.insert(datos.huella);
                        resultado.situacion = SituacionFichero::Importado;
                        informe.importados += 1;
                    }
                }
            }
            informe.ficheros.push(resultado);
        }
        Ok(informe)
    }

    /// Aplica una acción a varios certificados (los filtrados en pantalla). Los que no existen
    /// cuentan como fallidos; el resto se procesa aunque alguno falle.
    pub fn en_bloque(&self, accion: AccionEnBloque, huellas: &[String]) -> Result<ResultadoEnBloque, ErrorApp> {
        let mut resultado = ResultadoEnBloque { accion, correctos: 0, omitidos: 0, fallidos: Vec::new() };
        let mut vistas = BTreeSet::new();
        for huella in huellas {
            let huella = huella.trim().to_lowercase();
            if !vistas.insert(huella.clone()) {
                continue;
            }
            let resumen = match self.obtener(&huella) {
                Ok(r) => r,
                Err(e) => {
                    resultado.fallidos.push(FalloEnBloque { huella, titular: String::new(), motivo: motivo_de(&e) });
                    continue;
                }
            };
            let titular = resumen.datos.titular.clone();
            let hecho = match accion {
                AccionEnBloque::Eliminar => self.eliminar(&huella).map(|_| true),
                AccionEnBloque::OlvidarClaves if !resumen.clave_guardada => Ok(false),
                AccionEnBloque::OlvidarClaves => self.recordar_clave(&huella, None).map(|_| true),
                AccionEnBloque::Comprobar if !resumen.clave_guardada => Ok(false),
                AccionEnBloque::Comprobar => self.identidad(&huella, None).map(|_| true),
            };
            match hecho {
                Ok(true) => resultado.correctos += 1,
                Ok(false) => resultado.omitidos += 1,
                Err(e) => resultado.fallidos.push(FalloEnBloque { huella, titular, motivo: motivo_de(&e) }),
            }
        }
        Ok(resultado)
    }

    /// Índice de uso por las empresas; `None` si todavía no se ha construido.
    pub fn indice_usos(&self) -> Result<Option<IndiceUsos>, ErrorApp> {
        Ok(self.archivo.leer_usos()?)
    }

    /// Construye el índice con `calcular` (que abre las empresas) y lo guarda. Mientras tanto,
    /// las anotaciones esperan para no perderse.
    pub fn reconstruir_usos(&self, calcular: impl FnOnce() -> Result<IndiceUsos, ErrorApp>) -> Result<IndiceUsos, ErrorApp> {
        let _guardia = self.usos.lock().unwrap_or_else(|e| e.into_inner());
        let indice = calcular()?;
        self.archivo.guardar_usos(&indice)?;
        Ok(indice)
    }

    /// Anota que la empresa `codigo` usa ahora `huella` (o ninguno). No hace nada mientras no
    /// exista el índice: se construirá entero la primera vez que se pida.
    pub fn anotar_uso(&self, codigo: &str, huella: Option<&str>) -> Result<(), ErrorApp> {
        let _guardia = self.usos.lock().unwrap_or_else(|e| e.into_inner());
        let Some(mut indice) = self.archivo.leer_usos()? else { return Ok(()) };
        for empresas in indice.values_mut() {
            empresas.remove(codigo);
        }
        if let Some(huella) = huella.map(|h| h.trim().to_lowercase()).filter(|h| !h.is_empty()) {
            indice.entry(huella).or_default().insert(codigo.to_string());
        }
        indice.retain(|_, empresas| !empresas.is_empty());
        self.archivo.guardar_usos(&indice)?;
        Ok(())
    }

    /// Quita el certificado del almacén y olvida su contraseña.
    pub fn eliminar(&self, huella: &str) -> Result<(), ErrorApp> {
        let huella = huella.trim().to_lowercase();
        if !self.archivo.borrar(&huella)? {
            return Err(no_encontrado());
        }
        self.custodio.borrar(&huella);
        Ok(())
    }

    /// Recuerda u olvida la contraseña de un certificado ya guardado (se comprueba antes).
    pub fn recordar_clave(&self, huella: &str, clave: Option<&str>) -> Result<ResumenCertificado, ErrorApp> {
        let resumen = self.obtener(huella)?;
        match clave {
            Some(clave) => {
                self.abrir(&resumen.datos.huella, clave)?;
                self.custodio.guardar(&resumen.datos.huella, clave).map_err(|mensaje| ErrorApp::NoPermitido { mensaje })?;
            }
            None => self.custodio.borrar(&resumen.datos.huella),
        }
        self.obtener(huella)
    }

    /// Certificado con su clave privada para usarlo hoy: con la contraseña dada o, si no se da,
    /// con la recordada. Falla si está caducado.
    pub fn identidad(&self, huella: &str, clave: Option<&str>) -> Result<Identidad, ErrorApp> {
        let huella = huella.trim().to_lowercase();
        let recordada = if clave.is_none() { self.custodio.leer(&huella) } else { None };
        let Some(clave) = clave.or(recordada.as_deref().map(String::as_str)) else {
            return Err(ErrorApp::Validacion {
                errores: vec![ErrorCampo { campo: "clave", mensaje: "escribe la contraseña del certificado".into() }],
            });
        };
        let identidad = self.abrir(&huella, clave)?;
        let hoy = self.reloj.hoy();
        if !identidad.datos.es_valido(hoy) {
            return Err(ErrorApp::NoPermitido {
                mensaje: format!(
                    "el certificado de {} no es válido hoy (vale del {} al {})",
                    identidad.datos.titular,
                    identidad.datos.valido_desde.format("%d/%m/%Y"),
                    identidad.datos.valido_hasta.format("%d/%m/%Y")
                ),
            });
        }
        Ok(identidad)
    }

    fn abrir(&self, huella: &str, clave: &str) -> Result<Identidad, ErrorApp> {
        let pkcs12 = self.archivo.pkcs12(huella)?.ok_or_else(no_encontrado)?;
        self.lector.leer(&pkcs12, clave).map_err(error_lectura)
    }

    fn resumir(&self, datos: DatosCertificado) -> ResumenCertificado {
        let clave_guardada = self.custodio.leer(&datos.huella).is_some();
        ResumenCertificado { estado: datos.estado(self.reloj.hoy()), clave_guardada, datos }
    }
}

/// Texto corto de un error para los informes.
fn motivo_de(e: &ErrorApp) -> String {
    match e {
        ErrorApp::Validacion { errores } => errores.iter().map(|c| c.mensaje.clone()).collect::<Vec<_>>().join("; "),
        otro => otro.to_string(),
    }
}

fn no_encontrado() -> ErrorApp {
    ErrorApp::NoPermitido { mensaje: "ese certificado no está en el almacén".into() }
}

fn error_lectura(e: ErrorLectura) -> ErrorApp {
    match e {
        ErrorLectura::ClaveIncorrecta => ErrorApp::Validacion {
            errores: vec![ErrorCampo { campo: "clave", mensaje: "la contraseña no es la del certificado".into() }],
        },
        ErrorLectura::Formato(detalle) => ErrorApp::NoPermitido {
            mensaje: format!("no se puede leer el certificado: {detalle}"),
        },
    }
}

/// Adaptadores falsos para las pruebas de este módulo y del envío a la AEAT.
#[cfg(test)]
pub(crate) mod falsos {
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    use chrono::NaiveDate;

    use super::*;

    /// Lector de mentira: el «PKCS#12» es `huella:clave:fin[:nif]` (fin = año de caducidad).
    pub(crate) struct LectorFalso;

    impl LectorCertificados for LectorFalso {
        fn leer(&self, pkcs12: &[u8], clave: &str) -> Result<Identidad, ErrorLectura> {
            let texto = std::str::from_utf8(pkcs12).map_err(|e| ErrorLectura::Formato(e.to_string()))?;
            // `huella:clave:fin` o `huella:clave:fin:nif` (por omisión, 12345671F).
            let (huella, buena, fin, nif) = match texto.split(':').collect::<Vec<_>>()[..] {
                [huella, buena, fin] => (huella, buena, fin, "12345671F"),
                [huella, buena, fin, nif] => (huella, buena, fin, nif),
                _ => return Err(ErrorLectura::Formato("no es un PKCS#12".into())),
            };
            if clave != buena {
                return Err(ErrorLectura::ClaveIncorrecta);
            }
            let datos = DatosCertificado {
                huella: huella.into(),
                titular: format!("TITULAR {huella}"),
                nif_titular: Some(nif.into()),
                entidad: None,
                nif_entidad: None,
                emisor: "AC PRUEBAS".into(),
                numero_serie: "1".into(),
                valido_desde: NaiveDate::from_ymd_opt(2020, 1, 1).unwrap(),
                valido_hasta: NaiveDate::from_ymd_opt(fin.parse().unwrap(), 12, 31).unwrap(),
                autenticacion_cliente: true,
            };
            Ok(Identidad { datos, clave_privada: Zeroizing::new(vec![1, 2, 3]), cadena: vec![vec![4]] })
        }
    }

    #[derive(Default)]
    pub(crate) struct ArchivoEnMemoria {
        ficheros: Mutex<BTreeMap<String, (DatosCertificado, Vec<u8>)>>,
        usos: Mutex<Option<IndiceUsos>>,
    }

    impl ArchivoCertificados for ArchivoEnMemoria {
        fn leer_usos(&self) -> Result<Option<IndiceUsos>, ErrorRepositorio> {
            Ok(self.usos.lock().unwrap().clone())
        }
        fn guardar_usos(&self, usos: &IndiceUsos) -> Result<(), ErrorRepositorio> {
            *self.usos.lock().unwrap() = Some(usos.clone());
            Ok(())
        }
        fn guardar(&self, datos: &DatosCertificado, pkcs12: &[u8]) -> Result<(), ErrorRepositorio> {
            self.ficheros.lock().unwrap().insert(datos.huella.clone(), (datos.clone(), pkcs12.to_vec()));
            Ok(())
        }
        fn listar(&self) -> Result<Vec<DatosCertificado>, ErrorRepositorio> {
            Ok(self.ficheros.lock().unwrap().values().map(|(d, _)| d.clone()).collect())
        }
        fn pkcs12(&self, huella: &str) -> Result<Option<Vec<u8>>, ErrorRepositorio> {
            Ok(self.ficheros.lock().unwrap().get(huella).map(|(_, p)| p.clone()))
        }
        fn borrar(&self, huella: &str) -> Result<bool, ErrorRepositorio> {
            Ok(self.ficheros.lock().unwrap().remove(huella).is_some())
        }
    }

    #[derive(Default)]
    pub(crate) struct LlaveroEnMemoria(Mutex<BTreeMap<String, String>>);

    impl CustodioClaves for LlaveroEnMemoria {
        fn disponible(&self) -> bool {
            true
        }
        fn guardar(&self, huella: &str, clave: &str) -> Result<(), String> {
            self.0.lock().unwrap().insert(huella.into(), clave.into());
            Ok(())
        }
        fn leer(&self, huella: &str) -> Option<Zeroizing<String>> {
            self.0.lock().unwrap().get(huella).cloned().map(Zeroizing::new)
        }
        fn borrar(&self, huella: &str) {
            self.0.lock().unwrap().remove(huella);
        }
    }

}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::falsos::*;
    use super::*;
    use crate::RelojFijo;

    fn gestor(custodio: Arc<dyn CustodioClaves>) -> GestorCertificados {
        let hoy = NaiveDate::from_ymd_opt(2026, 10, 22).unwrap();
        GestorCertificados::new(Arc::new(LectorFalso), Arc::new(ArchivoEnMemoria::default()), custodio, Arc::new(RelojFijo(hoy)))
    }

    fn campo_error(e: ErrorApp) -> &'static str {
        match e {
            ErrorApp::Validacion { errores } => errores[0].campo,
            otro => panic!("se esperaba un error de validación: {otro:?}"),
        }
    }

    #[test]
    fn importa_comprobando_la_contrasena_y_la_recuerda_si_se_pide() {
        let g = gestor(Arc::new(LlaveroEnMemoria::default()));
        assert_eq!(campo_error(g.importar(b"aa:secreta:2027", "otra", true).unwrap_err()), "clave");
        assert!(g.listar().unwrap().is_empty());

        let r = g.importar(b"aa:secreta:2027", "secreta", true).unwrap();
        assert!(r.clave_guardada);
        assert_eq!(r.estado, EstadoCertificado::Vigente);
        assert_eq!(g.identidad("AA", None).unwrap().clave_privada.as_slice(), [1, 2, 3]);

        let r = g.importar(b"aa:secreta:2027", "secreta", false).unwrap();
        assert!(!r.clave_guardada);
        assert_eq!(campo_error(g.identidad("aa", None).err().unwrap()), "clave");
        assert!(g.identidad("aa", Some("secreta")).is_ok());
        assert_eq!(g.listar().unwrap().len(), 1);
    }

    #[test]
    fn un_certificado_caducado_se_guarda_pero_no_se_usa() {
        let g = gestor(Arc::new(LlaveroEnMemoria::default()));
        let r = g.importar(b"bb:x:2023", "x", true).unwrap();
        assert_eq!(r.estado, EstadoCertificado::Caducado);
        let ErrorApp::NoPermitido { mensaje } = g.identidad("bb", None).err().unwrap() else { panic!() };
        assert!(mensaje.contains("31/12/2023"), "{mensaje}");
    }

    #[test]
    fn recordar_olvidar_y_eliminar() {
        let g = gestor(Arc::new(LlaveroEnMemoria::default()));
        g.importar(b"cc:k:2027", "k", false).unwrap();
        assert_eq!(campo_error(g.recordar_clave("cc", Some("mala")).unwrap_err()), "clave");
        assert!(g.recordar_clave("cc", Some("k")).unwrap().clave_guardada);
        assert!(!g.recordar_clave("cc", None).unwrap().clave_guardada);
        assert_eq!(g.para_nif("12345671F").unwrap().len(), 1);
        assert!(g.para_nif("B12345674").unwrap().is_empty());
        g.eliminar("cc").unwrap();
        assert!(g.eliminar("cc").is_err());
        assert!(g.listar().unwrap().is_empty());
    }

    #[test]
    fn sin_llavero_no_se_puede_recordar() {
        let g = gestor(Arc::new(SinCustodio));
        assert!(!g.llavero_disponible());
        assert!(matches!(g.importar(b"dd:k:2027", "k", true), Err(ErrorApp::NoPermitido { .. })));
        assert!(!g.importar(b"dd:k:2027", "k", false).unwrap().clave_guardada);
    }

    fn fichero(huella: &str, clave: &str, fin: &str) -> FicheroPorImportar {
        FicheroPorImportar { ruta: format!("/carpeta/{huella}.p12"), contenido: format!("{huella}:{clave}:{fin}").into_bytes() }
    }

    #[test]
    fn importa_una_carpeta_con_informe_de_cada_fichero() {
        let g = gestor(Arc::new(LlaveroEnMemoria::default()));
        g.importar(b"aa:comun:2027", "comun", false).unwrap();
        let ficheros = [
            fichero("aa", "comun", "2027"),  // ya estaba
            fichero("bb", "comun", "2027"),  // importado
            fichero("cc", "propia", "2027"), // contraseña distinta
            FicheroPorImportar { ruta: "/carpeta/roto.p12".into(), contenido: b"basura".to_vec() },
            fichero("bb", "comun", "2027"), // repetido en la carpeta: ya estaba
            fichero("dd", "comun", "2023"), // caducado: se importa igualmente
        ];
        let informe = g.importar_varios(&ficheros, "comun", true).unwrap();
        assert_eq!((informe.importados, informe.ya_estaban, informe.clave_incorrecta, informe.ilegibles), (2, 2, 1, 1));
        let situaciones: Vec<_> = informe.ficheros.iter().map(|f| f.situacion).collect();
        use SituacionFichero::*;
        assert_eq!(situaciones, [YaEstaba, Importado, ClaveIncorrecta, Ilegible, YaEstaba, Importado]);
        assert!(informe.ficheros[3].motivo.is_some());
        assert_eq!(informe.ficheros[1].titular.as_deref(), Some("TITULAR bb"));
        assert_eq!(g.listar().unwrap().len(), 3);
        // Se recuerda la contraseña de los nuevos, no la del que ya estaba.
        assert!(g.obtener("bb").unwrap().clave_guardada);
        assert!(!g.obtener("aa").unwrap().clave_guardada);
        // Y el que falló se importa luego con su contraseña.
        let informe = g.importar_varios(&ficheros[2..3], "propia", false).unwrap();
        assert_eq!(informe.importados, 1);
    }

    #[test]
    fn importar_una_carpeta_pidiendo_recordar_exige_llavero() {
        let g = gestor(Arc::new(SinCustodio));
        let e = g.importar_varios(&[fichero("aa", "k", "2027")], "k", true).unwrap_err();
        assert!(matches!(e, ErrorApp::NoPermitido { .. }));
        assert!(g.listar().unwrap().is_empty());
        assert_eq!(g.importar_varios(&[fichero("aa", "k", "2027")], "k", false).unwrap().importados, 1);
    }

    #[test]
    fn acciones_en_bloque() {
        let g = gestor(Arc::new(LlaveroEnMemoria::default()));
        g.importar(b"aa:k:2027", "k", true).unwrap();
        g.importar(b"bb:k:2023", "k", true).unwrap(); // caducado, con contraseña
        g.importar(b"cc:k:2027", "k", false).unwrap(); // sin contraseña recordada
        let todas: Vec<String> = ["aa", "bb", "cc", "AA", "zz"].map(String::from).into();

        let r = g.en_bloque(AccionEnBloque::Comprobar, &todas).unwrap();
        assert_eq!((r.correctos, r.omitidos), (1, 1));
        assert_eq!(r.fallidos.iter().map(|f| f.huella.as_str()).collect::<Vec<_>>(), ["bb", "zz"]);
        assert!(r.fallidos[0].motivo.contains("31/12/2023"), "{:?}", r.fallidos[0]);

        let r = g.en_bloque(AccionEnBloque::OlvidarClaves, &todas[..3]).unwrap();
        assert_eq!((r.correctos, r.omitidos, r.fallidos.len()), (2, 1, 0));
        assert!(g.listar().unwrap().iter().all(|c| !c.clave_guardada));

        let r = g.en_bloque(AccionEnBloque::Eliminar, &["bb".into(), "bb".into()]).unwrap();
        assert_eq!((r.correctos, r.fallidos.len()), (1, 0), "un duplicado en la lista no cuenta dos veces");
        assert_eq!(g.listar().unwrap().len(), 2);
    }

    #[test]
    fn el_indice_de_usos_se_mantiene_incrementalmente_solo_si_existe() {
        let g = gestor(Arc::new(LlaveroEnMemoria::default()));
        g.anotar_uso("00001", Some("aa")).unwrap();
        assert_eq!(g.indice_usos().unwrap(), None, "sin índice no se anota nada");

        let indice = g.reconstruir_usos(|| Ok(IndiceUsos::from([("aa".to_string(), BTreeSet::from(["00001".to_string()]))]))).unwrap();
        assert_eq!(g.indice_usos().unwrap(), Some(indice));

        g.anotar_uso("00002", Some("AA ")).unwrap();
        g.anotar_uso("00003", Some("bb")).unwrap();
        let usos = g.indice_usos().unwrap().unwrap();
        assert_eq!(usos["aa"], BTreeSet::from(["00001".to_string(), "00002".to_string()]));
        assert_eq!(usos["bb"].len(), 1);

        // Cambiar de certificado mueve a la empresa; quitarlo la saca y limpia las entradas vacías.
        g.anotar_uso("00001", Some("bb")).unwrap();
        g.anotar_uso("00002", None).unwrap();
        let usos = g.indice_usos().unwrap().unwrap();
        assert_eq!(usos.keys().collect::<Vec<_>>(), ["bb"]);
        assert_eq!(usos["bb"], BTreeSet::from(["00001".to_string(), "00003".to_string()]));
    }

    #[test]
    fn resumen_de_caducidades_del_almacen() {
        let g = gestor(Arc::new(LlaveroEnMemoria::default()));
        g.importar(b"aa:k:2027", "k", false).unwrap();
        g.importar(b"bb:k:2023", "k", false).unwrap();
        let r = g.resumen_caducidades().unwrap();
        assert_eq!((r.caducados, r.caducan_pronto, r.total), (1, 0, 2));
    }
}
