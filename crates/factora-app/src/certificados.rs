//! Almacén de certificados electrónicos de Factora, común a todas las empresas (una asesoría
//! guarda los de sus clientes). Cada empresa elige el suyo en su configuración.
//!
//! El fichero PKCS#12 se guarda tal cual, cifrado con su contraseña; la contraseña solo se
//! recuerda si el usuario lo pide y entonces la guarda el llavero del sistema, nunca Factora.

use std::sync::Arc;

use factora_core::certificado::{DatosCertificado, EstadoCertificado};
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

/// Puerto: dónde se guardan los ficheros y sus datos públicos.
pub trait ArchivoCertificados: Send + Sync {
    fn guardar(&self, datos: &DatosCertificado, pkcs12: &[u8]) -> Result<(), ErrorRepositorio>;
    fn listar(&self) -> Result<Vec<DatosCertificado>, ErrorRepositorio>;
    fn pkcs12(&self, huella: &str) -> Result<Option<Vec<u8>>, ErrorRepositorio>;
    fn borrar(&self, huella: &str) -> Result<bool, ErrorRepositorio>;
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

#[derive(Clone)]
pub struct GestorCertificados {
    lector: Arc<dyn LectorCertificados>,
    archivo: Arc<dyn ArchivoCertificados>,
    custodio: Arc<dyn CustodioClaves>,
    reloj: Arc<dyn Reloj>,
}

impl GestorCertificados {
    pub fn new(
        lector: Arc<dyn LectorCertificados>,
        archivo: Arc<dyn ArchivoCertificados>,
        custodio: Arc<dyn CustodioClaves>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self { lector, archivo, custodio, reloj }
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
    pub(crate) struct ArchivoEnMemoria(Mutex<BTreeMap<String, (DatosCertificado, Vec<u8>)>>);

    impl ArchivoCertificados for ArchivoEnMemoria {
        fn guardar(&self, datos: &DatosCertificado, pkcs12: &[u8]) -> Result<(), ErrorRepositorio> {
            self.0.lock().unwrap().insert(datos.huella.clone(), (datos.clone(), pkcs12.to_vec()));
            Ok(())
        }
        fn listar(&self) -> Result<Vec<DatosCertificado>, ErrorRepositorio> {
            Ok(self.0.lock().unwrap().values().map(|(d, _)| d.clone()).collect())
        }
        fn pkcs12(&self, huella: &str) -> Result<Option<Vec<u8>>, ErrorRepositorio> {
            Ok(self.0.lock().unwrap().get(huella).map(|(_, p)| p.clone()))
        }
        fn borrar(&self, huella: &str) -> Result<bool, ErrorRepositorio> {
            Ok(self.0.lock().unwrap().remove(huella).is_some())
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
}
