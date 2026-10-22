//! Lectura de ficheros PKCS#12 (RFC 7292): comprobación del MAC con la contraseña, descifrado
//! de los contenidos y de la clave privada, y emparejado de la clave con su certificado.
//!
//! Cifrados admitidos: PBES2 con PBKDF2 y AES-CBC (OpenSSL 3, Windows recientes) y los de
//! PKCS#12 antiguos con 3DES o RC2 (FNMT, Windows antiguos), que OpenSSL 3 ya no lee sin el
//! proveedor «legacy».

use aes::{Aes128, Aes192, Aes256};
use cbc::cipher::block_padding::Pkcs7;
use cbc::cipher::{BlockCipherDecrypt, BlockModeDecrypt, InnerIvInit, KeyInit};
use factora_app::{ErrorLectura, Identidad, LectorCertificados};
use hmac::{EagerHash, Hmac, Mac};
use sha1::Sha1;
use sha2::Digest;
use sha2::digest::block_api::BlockSizeUser;
use sha2::{Sha256, Sha384, Sha512};
use zeroize::Zeroizing;

use crate::ber::{self, CONTEXTO_0, Elemento, OCTETOS, Resultado, SECUENCIA};
use crate::x509;

const DATOS: &str = "1.2.840.113549.1.7.1";
const DATOS_CIFRADOS: &str = "1.2.840.113549.1.7.6";
const BOLSA_CLAVE: &str = "1.2.840.113549.1.12.10.1.1";
const BOLSA_CLAVE_CIFRADA: &str = "1.2.840.113549.1.12.10.1.2";
const BOLSA_CERTIFICADO: &str = "1.2.840.113549.1.12.10.1.3";
const CERTIFICADO_X509: &str = "1.2.840.113549.1.9.22.1";
const ID_CLAVE_LOCAL: &str = "1.2.840.113549.1.9.21";

const SHA1: &str = "1.3.14.3.2.26";
const SHA256: &str = "2.16.840.1.101.3.4.2.1";
const SHA384: &str = "2.16.840.1.101.3.4.2.2";
const SHA512: &str = "2.16.840.1.101.3.4.2.3";

const PBE_SHA1_3DES: &str = "1.2.840.113549.1.12.1.3";
const PBE_SHA1_2DES: &str = "1.2.840.113549.1.12.1.4";
const PBE_SHA1_RC2_128: &str = "1.2.840.113549.1.12.1.5";
const PBE_SHA1_RC2_40: &str = "1.2.840.113549.1.12.1.6";
const PBES2: &str = "1.2.840.113549.1.5.13";
const PBKDF2: &str = "1.2.840.113549.1.5.12";
const HMAC_SHA1: &str = "1.2.840.113549.2.7";
const HMAC_SHA256: &str = "1.2.840.113549.2.9";
const HMAC_SHA384: &str = "1.2.840.113549.2.10";
const HMAC_SHA512: &str = "1.2.840.113549.2.11";
const AES128_CBC: &str = "2.16.840.1.101.3.4.1.2";
const AES192_CBC: &str = "2.16.840.1.101.3.4.1.22";
const AES256_CBC: &str = "2.16.840.1.101.3.4.1.42";
const DES_EDE3_CBC: &str = "1.2.840.113549.3.7";

/// Iteraciones máximas que se aceptan (un fichero malicioso podría pedir miles de millones).
const ITERACIONES_MAXIMAS: u64 = 10_000_000;

/// Lector de PKCS#12 en Rust puro.
#[derive(Debug, Clone, Copy, Default)]
pub struct LectorPkcs12;

impl LectorCertificados for LectorPkcs12 {
    fn leer(&self, pkcs12: &[u8], clave: &str) -> Result<Identidad, ErrorLectura> {
        let contenido = abrir(pkcs12, clave)?;
        let datos = x509::datos(&contenido.certificado).map_err(ErrorLectura::Formato)?;
        let mut cadena = vec![contenido.certificado];
        cadena.extend(contenido.otros);
        Ok(Identidad { datos, clave_privada: contenido.clave_privada, cadena })
    }
}

struct Contenido {
    clave_privada: Zeroizing<Vec<u8>>,
    certificado: Vec<u8>,
    otros: Vec<Vec<u8>>,
}

struct Bolsa<T> {
    valor: T,
    id_local: Option<Vec<u8>>,
}

fn formato(e: String) -> ErrorLectura {
    ErrorLectura::Formato(e)
}

fn abrir(pkcs12: &[u8], clave: &str) -> Result<Contenido, ErrorLectura> {
    let pfx = ber::leer(pkcs12).map_err(|_| formato("el fichero no es un certificado PKCS#12 (.p12, .pfx)".into()))?;
    let pfx = pfx.esperar(SECUENCIA).map_err(formato)?;
    if pfx.hijo(0).and_then(Elemento::entero).map_err(formato)? != 3 {
        return Err(formato("versión de PKCS#12 no admitida".into()));
    }
    let seguro = pfx.hijo(1).map_err(formato)?;
    if seguro.hijo(0).and_then(Elemento::oid).map_err(formato)? != DATOS {
        return Err(formato("PKCS#12 firmado con clave pública: no admitido".into()));
    }
    let octetos = seguro.hijo(1).and_then(|e| e.hijo(0)).and_then(Elemento::octetos).map_err(formato)?;

    // La contraseña vacía puede venir como «sin contraseña» o como BMPString vacío.
    let candidatas: Vec<Zeroizing<Vec<u8>>> =
        if clave.is_empty() { vec![bmp(""), Zeroizing::new(Vec::new())] } else { vec![bmp(clave)] };
    let clave_bmp = match pfx.hijos.get(2) {
        Some(mac) => candidatas
            .into_iter()
            .find_map(|c| match comprobar_mac(mac, &octetos, &c) {
                Ok(true) => Some(Ok(c)),
                Ok(false) => None,
                Err(e) => Some(Err(e)),
            })
            .ok_or(ErrorLectura::ClaveIncorrecta)?
            .map_err(formato)?,
        None => candidatas.into_iter().next().unwrap_or_default(),
    };

    let mut claves = Vec::new();
    let mut certificados = Vec::new();
    let lista = ber::leer(&octetos).map_err(formato)?;
    for info in &lista.esperar(SECUENCIA).map_err(formato)?.hijos {
        let tipo = info.hijo(0).and_then(Elemento::oid).map_err(formato)?;
        let contenido = info.hijo(1).and_then(|e| e.hijo(0)).map_err(formato)?;
        let bolsas = match tipo.as_str() {
            DATOS => contenido.octetos().map_err(formato)?,
            DATOS_CIFRADOS => {
                let cifrado = contenido.hijo(1).map_err(formato)?;
                let algoritmo = cifrado.hijo(1).map_err(formato)?;
                let datos = cifrado.hijo(2).and_then(Elemento::octetos).map_err(formato)?;
                descifrar(algoritmo, &datos, &clave_bmp, clave)?.to_vec()
            }
            otro => return Err(formato(format!("contenido PKCS#12 no admitido ({otro})"))),
        };
        leer_bolsas(&bolsas, &clave_bmp, clave, &mut claves, &mut certificados)?;
    }

    let mut claves = claves.into_iter();
    let clave_privada = claves.next().ok_or_else(|| formato("el fichero no contiene ninguna clave privada".into()))?;
    if claves.next().is_some() {
        return Err(formato("el fichero contiene varias claves privadas; expórtalo con un solo certificado".into()));
    }
    let posicion = elegir_certificado(&clave_privada, &certificados)
        .ok_or_else(|| formato("el fichero no contiene el certificado de la clave privada".into()))?;
    let certificado = certificados.remove(posicion).valor;
    Ok(Contenido { clave_privada: clave_privada.valor, certificado, otros: certificados.into_iter().map(|b| b.valor).collect() })
}

/// El certificado con el mismo identificador local que la clave o, si no lo hay, el único que
/// no ha emitido a ningún otro (el del titular, no los de las autoridades).
fn elegir_certificado(clave: &Bolsa<Zeroizing<Vec<u8>>>, certificados: &[Bolsa<Vec<u8>>]) -> Option<usize> {
    if let Some(id) = &clave.id_local
        && let Some(i) = certificados.iter().position(|c| c.id_local.as_ref() == Some(id))
    {
        return Some(i);
    }
    let finales: Vec<usize> = (0..certificados.len())
        .filter(|&i| !certificados.iter().enumerate().any(|(j, c)| j != i && x509::emitido_por(&certificados[i].valor, &c.valor)))
        .collect();
    (finales.len() == 1).then(|| finales[0])
}

fn leer_bolsas(
    datos: &[u8],
    clave_bmp: &[u8],
    clave: &str,
    claves: &mut Vec<Bolsa<Zeroizing<Vec<u8>>>>,
    certificados: &mut Vec<Bolsa<Vec<u8>>>,
) -> Result<(), ErrorLectura> {
    let bolsas = ber::leer(datos).map_err(|_| ErrorLectura::ClaveIncorrecta)?;
    for bolsa in &bolsas.esperar(SECUENCIA).map_err(formato)?.hijos {
        let tipo = bolsa.hijo(0).and_then(Elemento::oid).map_err(formato)?;
        let valor = bolsa.hijo(1).and_then(|e| e.esperar(CONTEXTO_0)).and_then(|e| e.hijo(0)).map_err(formato)?;
        let id_local = bolsa.hijos.get(2).and_then(id_local);
        match tipo.as_str() {
            BOLSA_CLAVE => claves.push(Bolsa { valor: Zeroizing::new(valor.a_der()), id_local }),
            BOLSA_CLAVE_CIFRADA => {
                let algoritmo = valor.hijo(0).map_err(formato)?;
                let cifrada = valor.hijo(1).and_then(Elemento::octetos).map_err(formato)?;
                let pkcs8 = descifrar(algoritmo, &cifrada, clave_bmp, clave)?;
                let der = ber::leer(&pkcs8).map_err(|_| ErrorLectura::ClaveIncorrecta)?.a_der();
                claves.push(Bolsa { valor: Zeroizing::new(der), id_local });
            }
            BOLSA_CERTIFICADO => {
                if valor.hijo(0).and_then(Elemento::oid).map_err(formato)? == CERTIFICADO_X509 {
                    let der = valor.hijo(1).and_then(|e| e.hijo(0)).and_then(Elemento::octetos).map_err(formato)?;
                    certificados.push(Bolsa { valor: der, id_local });
                }
            }
            // Listas de revocación, secretos y bolsas anidadas no hacen falta.
            _ => {}
        }
    }
    Ok(())
}

fn id_local(atributos: &Elemento) -> Option<Vec<u8>> {
    atributos.hijos.iter().find(|a| a.hijo(0).and_then(Elemento::oid).ok().as_deref() == Some(ID_CLAVE_LOCAL))?.hijo(1).ok()?.hijo(0).ok()?.octetos().ok()
}

/// Contraseña como BMPString (UTF-16 big-endian) terminado en dos ceros, como pide PKCS#12.
fn bmp(clave: &str) -> Zeroizing<Vec<u8>> {
    Zeroizing::new(clave.encode_utf16().chain([0]).flat_map(u16::to_be_bytes).collect())
}

fn comprobar_mac(mac: &Elemento, datos: &[u8], clave_bmp: &[u8]) -> Resultado<bool> {
    let resumen = mac.hijo(0)?;
    let algoritmo = resumen.hijo(0)?.hijo(0)?.oid()?;
    let esperado = resumen.hijo(1)?.octetos()?;
    let sal = mac.hijo(1)?.octetos()?;
    let iteraciones = mac.hijos.get(2).map_or(Ok(1), Elemento::entero)?;
    let iteraciones = limitar(iteraciones)?;
    fn calcular<D>(clave_bmp: &[u8], sal: &[u8], iteraciones: u32, datos: &[u8], esperado: &[u8]) -> bool
    where
        D: EagerHash + BlockSizeUser,
    {
        let clave = derivar::<D>(clave_bmp, sal, 3, iteraciones, <D as Digest>::output_size());
        let mut hmac = <Hmac<D> as hmac::KeyInit>::new_from_slice(&clave).expect("HMAC admite cualquier longitud de clave");
        hmac.update(datos);
        hmac.verify_slice(esperado).is_ok()
    }
    Ok(match algoritmo.as_str() {
        SHA1 => calcular::<Sha1>(clave_bmp, &sal, iteraciones, datos, &esperado),
        SHA256 => calcular::<Sha256>(clave_bmp, &sal, iteraciones, datos, &esperado),
        SHA384 => calcular::<Sha384>(clave_bmp, &sal, iteraciones, datos, &esperado),
        SHA512 => calcular::<Sha512>(clave_bmp, &sal, iteraciones, datos, &esperado),
        otro => return Err(format!("algoritmo de integridad no admitido ({otro})")),
    })
}

fn limitar(iteraciones: u64) -> Resultado<u32> {
    if iteraciones == 0 || iteraciones > ITERACIONES_MAXIMAS {
        return Err(format!("número de iteraciones no admitido ({iteraciones})"));
    }
    Ok(iteraciones as u32)
}

/// Derivación de claves de PKCS#12 (RFC 7292, apéndice B.2). `id`: 1 clave, 2 IV, 3 MAC.
fn derivar<D: Digest + BlockSizeUser>(clave_bmp: &[u8], sal: &[u8], id: u8, iteraciones: u32, longitud: usize) -> Zeroizing<Vec<u8>> {
    let v = D::block_size();
    let u = <D as Digest>::output_size();
    let repetir = |datos: &[u8]| -> Vec<u8> {
        if datos.is_empty() {
            return Vec::new();
        }
        let n = v * datos.len().div_ceil(v);
        datos.iter().copied().cycle().take(n).collect()
    };
    let diversificador = vec![id; v];
    let mut i = Zeroizing::new([repetir(sal), repetir(clave_bmp)].concat());
    let mut salida = Zeroizing::new(Vec::with_capacity(longitud + u));
    while salida.len() < longitud {
        let mut a = D::new().chain_update(&diversificador).chain_update(&*i).finalize();
        for _ in 1..iteraciones {
            a = D::digest(&a);
        }
        salida.extend_from_slice(&a);
        if salida.len() >= longitud {
            break;
        }
        let b: Vec<u8> = a.iter().copied().cycle().take(v).collect();
        for bloque in i.chunks_mut(v) {
            // bloque = (bloque + b + 1) mod 2^(8v)
            let mut acarreo = 1u16;
            for (x, y) in bloque.iter_mut().zip(&b).rev() {
                let suma = *x as u16 + *y as u16 + acarreo;
                *x = suma as u8;
                acarreo = suma >> 8;
            }
        }
    }
    salida.truncate(longitud);
    salida
}

fn descifrar(algoritmo: &Elemento, datos: &[u8], clave_bmp: &[u8], clave: &str) -> Result<Zeroizing<Vec<u8>>, ErrorLectura> {
    let oid = algoritmo.hijo(0).and_then(Elemento::oid).map_err(formato)?;
    let parametros = algoritmo.hijo(1).map_err(formato)?;
    let descifrado = match oid.as_str() {
        PBES2 => descifrar_pbes2(parametros, datos, clave).map_err(formato)?,
        PBE_SHA1_3DES | PBE_SHA1_2DES | PBE_SHA1_RC2_128 | PBE_SHA1_RC2_40 => {
            let sal = parametros.hijo(0).and_then(Elemento::octetos).map_err(formato)?;
            let iteraciones = parametros.hijo(1).and_then(Elemento::entero).and_then(limitar).map_err(formato)?;
            let longitud = match oid.as_str() {
                PBE_SHA1_3DES => 24,
                PBE_SHA1_2DES | PBE_SHA1_RC2_128 => 16,
                _ => 5,
            };
            let k = derivar::<Sha1>(clave_bmp, &sal, 1, iteraciones, longitud);
            let iv = derivar::<Sha1>(clave_bmp, &sal, 2, iteraciones, 8);
            match oid.as_str() {
                PBE_SHA1_3DES => cbc_descifrar(des::TdesEde3::new_from_slice(&k).ok(), &iv, datos),
                PBE_SHA1_2DES => cbc_descifrar(des::TdesEde2::new_from_slice(&k).ok(), &iv, datos),
                PBE_SHA1_RC2_128 => cbc_descifrar(rc2::Rc2::new_with_eff_key_len(&k, 128).into(), &iv, datos),
                _ => cbc_descifrar(rc2::Rc2::new_with_eff_key_len(&k, 40).into(), &iv, datos),
            }
        }
        otro => return Err(formato(format!("cifrado no admitido ({otro})"))),
    };
    // Con una contraseña equivocada (si el fichero no traía MAC) el relleno no cuadra.
    descifrado.ok_or(ErrorLectura::ClaveIncorrecta)
}

fn cbc_descifrar<C: BlockCipherDecrypt + Clone>(cifrador: Option<C>, iv: &[u8], datos: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    let modo = cbc::Decryptor::<C>::inner_iv_slice_init(cifrador?, iv).ok()?;
    let mut texto = Zeroizing::new(datos.to_vec());
    let longitud = modo.decrypt_padded::<Pkcs7>(&mut texto).ok()?.len();
    texto.truncate(longitud);
    Some(texto)
}

/// PBES2 (RFC 8018): PBKDF2 con HMAC y AES-CBC o 3DES. La contraseña va en UTF-8.
fn descifrar_pbes2(parametros: &Elemento, datos: &[u8], clave: &str) -> Resultado<Option<Zeroizing<Vec<u8>>>> {
    let derivacion = parametros.hijo(0)?;
    if derivacion.hijo(0)?.oid()? != PBKDF2 {
        return Err("derivación de clave no admitida".into());
    }
    let pbkdf2 = derivacion.hijo(1)?;
    let sal = pbkdf2.hijo(0)?.octetos()?;
    let iteraciones = limitar(pbkdf2.hijo(1)?.entero()?)?;
    let prf = pbkdf2
        .hijos
        .iter()
        .skip(2)
        .find(|e| e.etiqueta == SECUENCIA)
        .map(|e| e.hijo(0).and_then(Elemento::oid))
        .transpose()?
        .unwrap_or_else(|| HMAC_SHA1.into());
    let cifrado = parametros.hijo(1)?;
    let algoritmo = cifrado.hijo(0)?.oid()?;
    let iv = cifrado.hijo(1)?.esperar(OCTETOS)?.valor.clone();
    let longitud = match algoritmo.as_str() {
        AES128_CBC => 16,
        AES192_CBC | DES_EDE3_CBC => 24,
        AES256_CBC => 32,
        otro => return Err(format!("cifrado no admitido ({otro})")),
    };
    let mut k = Zeroizing::new(vec![0u8; longitud]);
    let clave = clave.as_bytes();
    match prf.as_str() {
        HMAC_SHA1 => pbkdf2::pbkdf2_hmac::<Sha1>(clave, &sal, iteraciones, &mut k),
        HMAC_SHA256 => pbkdf2::pbkdf2_hmac::<Sha256>(clave, &sal, iteraciones, &mut k),
        HMAC_SHA384 => pbkdf2::pbkdf2_hmac::<Sha384>(clave, &sal, iteraciones, &mut k),
        HMAC_SHA512 => pbkdf2::pbkdf2_hmac::<Sha512>(clave, &sal, iteraciones, &mut k),
        otro => return Err(format!("función de derivación no admitida ({otro})")),
    }
    Ok(match algoritmo.as_str() {
        AES128_CBC => cbc_descifrar(Aes128::new_from_slice(&k).ok(), &iv, datos),
        AES192_CBC => cbc_descifrar(Aes192::new_from_slice(&k).ok(), &iv, datos),
        AES256_CBC => cbc_descifrar(Aes256::new_from_slice(&k).ok(), &iv, datos),
        _ => cbc_descifrar(des::TdesEde3::new_from_slice(&k).ok(), &iv, datos),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PERSONA_LEGACY: &[u8] = include_bytes!("../tests/datos/persona-legacy.p12");

    /// Codificación BER como la de Windows: longitudes indefinidas y cadenas de octetos
    /// troceadas (el contenido de las cadenas no cambia, así que el MAC sigue valiendo).
    fn a_ber(e: &Elemento) -> Vec<u8> {
        if !e.es_construido() {
            if e.etiqueta == OCTETOS && e.valor.len() > 100 {
                let mut salida = vec![0x24, 0x80];
                for trozo in e.valor.chunks(100) {
                    salida.extend(Elemento { etiqueta: OCTETOS, valor: trozo.to_vec(), hijos: vec![] }.a_der());
                }
                salida.extend([0, 0]);
                return salida;
            }
            return e.a_der();
        }
        let mut salida = vec![e.etiqueta, 0x80];
        for h in &e.hijos {
            salida.extend(a_ber(h));
        }
        salida.extend([0, 0]);
        salida
    }

    #[test]
    fn lee_la_codificacion_ber_de_windows() {
        let ber = a_ber(&ber::leer(PERSONA_LEGACY).unwrap());
        assert_ne!(ber, PERSONA_LEGACY);
        let identidad = LectorPkcs12.leer(&ber, "factora").unwrap();
        assert_eq!(identidad.datos.nif_titular.as_deref(), Some("99999999R"));
        assert!(matches!(LectorPkcs12.leer(&ber, "otra"), Err(ErrorLectura::ClaveIncorrecta)));
    }

    #[test]
    fn derivacion_de_claves_de_pkcs12() {
        // Vector de prueba de BouncyCastle (PKCS12Test): contraseña «smeg», SHA-1.
        let sal = [0x0a, 0x58, 0xcf, 0x64, 0x53, 0x0d, 0x82, 0x3f];
        let clave = derivar::<Sha1>(&bmp("smeg"), &sal, 1, 1, 24);
        assert_eq!(
            clave.as_slice(),
            [
                0x8a, 0xaa, 0xe6, 0x29, 0x7b, 0x6c, 0xb0, 0x46, 0x42, 0xab, 0x5b, 0x07, 0x78, 0x51, 0x28, 0x4e, 0xb7, 0x12,
                0x8f, 0x1a, 0x2a, 0x7f, 0xbc, 0xa3
            ]
        );
    }
}
