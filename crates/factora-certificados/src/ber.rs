//! Lector ASN.1 tolerante: admite BER (longitudes indefinidas, cadenas de octetos troceadas),
//! que es como exportan los PKCS#12 Windows y la FNMT, además de DER.

/// Elemento ASN.1. Los construidos tienen `hijos`; los primitivos, `valor`. Un OCTET STRING
/// troceado se lee ya unido, como uno primitivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Elemento {
    pub etiqueta: u8,
    pub valor: Vec<u8>,
    pub hijos: Vec<Elemento>,
}

pub const ENTERO: u8 = 0x02;
pub const OCTETOS: u8 = 0x04;
pub const OID: u8 = 0x06;
pub const SECUENCIA: u8 = 0x30;
/// `[0]` construido (EXPLICIT o IMPLICIT de un tipo construido).
pub const CONTEXTO_0: u8 = 0xa0;

pub type Resultado<T> = Result<T, String>;

/// Lee un elemento; lo que haya detrás (relleno de algunos exportadores) se ignora.
pub fn leer(datos: &[u8]) -> Resultado<Elemento> {
    elemento(datos, 0).map(|(e, _)| e)
}

const PROFUNDIDAD_MAXIMA: usize = 64;

fn elemento(datos: &[u8], profundidad: usize) -> Resultado<(Elemento, &[u8])> {
    if profundidad > PROFUNDIDAD_MAXIMA {
        return Err("estructura ASN.1 demasiado anidada".into());
    }
    let (&etiqueta, datos) = datos.split_first().ok_or("ASN.1 truncado")?;
    if etiqueta & 0x1f == 0x1f {
        return Err("etiqueta ASN.1 no admitida".into());
    }
    let construido = etiqueta & 0x20 != 0;
    let (&primero, datos) = datos.split_first().ok_or("ASN.1 truncado")?;
    let mut hijos = Vec::new();
    let resto = if primero == 0x80 {
        if !construido {
            return Err("longitud indefinida en un elemento primitivo".into());
        }
        let mut quedan = datos;
        loop {
            if let Some(r) = quedan.strip_prefix(&[0, 0]) {
                break r;
            }
            let (hijo, r) = elemento(quedan, profundidad + 1)?;
            hijos.push(hijo);
            quedan = r;
        }
    } else {
        let (longitud, datos) = longitud(primero, datos)?;
        if datos.len() < longitud {
            return Err("ASN.1 truncado".into());
        }
        let (contenido, resto) = datos.split_at(longitud);
        if !construido {
            return Ok((Elemento { etiqueta, valor: contenido.to_vec(), hijos }, resto));
        }
        let mut quedan = contenido;
        while !quedan.is_empty() {
            let (hijo, r) = elemento(quedan, profundidad + 1)?;
            hijos.push(hijo);
            quedan = r;
        }
        resto
    };
    if etiqueta == OCTETOS | 0x20 {
        let valor = hijos.iter().map(|h| h.octetos()).collect::<Resultado<Vec<_>>>()?.concat();
        return Ok((Elemento { etiqueta: OCTETOS, valor, hijos: Vec::new() }, resto));
    }
    Ok((Elemento { etiqueta, valor: Vec::new(), hijos }, resto))
}

fn longitud(primero: u8, datos: &[u8]) -> Resultado<(usize, &[u8])> {
    if primero < 0x80 {
        return Ok((primero as usize, datos));
    }
    let n = (primero & 0x7f) as usize;
    if n > 4 || datos.len() < n {
        return Err("longitud ASN.1 no válida".into());
    }
    let (bytes, datos) = datos.split_at(n);
    Ok((bytes.iter().fold(0usize, |l, &b| l << 8 | b as usize), datos))
}

impl Elemento {
    pub fn es_construido(&self) -> bool {
        self.etiqueta & 0x20 != 0
    }

    pub fn hijo(&self, i: usize) -> Resultado<&Elemento> {
        self.hijos.get(i).ok_or_else(|| format!("falta el elemento {i} de una estructura ASN.1"))
    }

    pub fn esperar(&self, etiqueta: u8) -> Resultado<&Self> {
        if self.etiqueta == etiqueta {
            Ok(self)
        } else {
            Err(format!("se esperaba la etiqueta ASN.1 {etiqueta:#04x} y hay {:#04x}", self.etiqueta))
        }
    }

    /// Contenido de un OCTET STRING, o de un `[n] IMPLICIT OCTET STRING` (primitivo o troceado).
    pub fn octetos(&self) -> Resultado<Vec<u8>> {
        if self.es_construido() {
            Ok(self.hijos.iter().map(|h| h.octetos()).collect::<Resultado<Vec<_>>>()?.concat())
        } else {
            Ok(self.valor.clone())
        }
    }

    pub fn oid(&self) -> Resultado<String> {
        let valor = &self.esperar(OID)?.valor;
        let (&primero, resto) = valor.split_first().ok_or("OID vacío")?;
        let mut partes = vec![(primero / 40).min(2) as u64, primero as u64 - 40 * (primero / 40).min(2) as u64];
        let mut actual = 0u64;
        for &b in resto {
            actual = actual.checked_mul(128).ok_or("OID demasiado largo")? | (b & 0x7f) as u64;
            if b & 0x80 == 0 {
                partes.push(actual);
                actual = 0;
            }
        }
        Ok(partes.iter().map(u64::to_string).collect::<Vec<_>>().join("."))
    }

    pub fn entero(&self) -> Resultado<u64> {
        let valor = &self.esperar(ENTERO)?.valor;
        if valor.len() > 8 || valor.first().is_some_and(|b| b & 0x80 != 0) {
            return Err("entero ASN.1 fuera de rango".into());
        }
        Ok(valor.iter().fold(0u64, |n, &b| n << 8 | b as u64))
    }

    /// Codificación DER del elemento (las longitudes indefinidas pasan a definidas).
    pub fn a_der(&self) -> Vec<u8> {
        let contenido = if self.es_construido() { self.hijos.iter().flat_map(Elemento::a_der).collect() } else { self.valor.clone() };
        let mut salida = vec![self.etiqueta];
        let l = contenido.len();
        if l < 0x80 {
            salida.push(l as u8);
        } else {
            let bytes: Vec<u8> = l.to_be_bytes().into_iter().skip_while(|&b| b == 0).collect();
            salida.push(0x80 | bytes.len() as u8);
            salida.extend(bytes);
        }
        salida.extend(contenido);
        salida
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_longitudes_indefinidas_y_cadenas_troceadas() {
        // SEQUENCE (indefinida) { OCTET STRING troceado ("ab" + "c"), INTEGER 5 }
        let ber = [0x30, 0x80, 0x24, 0x80, 0x04, 0x02, b'a', b'b', 0x04, 0x01, b'c', 0x00, 0x00, 0x02, 0x01, 0x05, 0x00, 0x00];
        let e = leer(&ber).unwrap();
        assert_eq!(e.hijos.len(), 2);
        assert_eq!(e.hijo(0).unwrap().octetos().unwrap(), b"abc");
        assert_eq!(e.hijo(1).unwrap().entero().unwrap(), 5);
        assert_eq!(e.a_der(), [0x30, 0x08, 0x04, 0x03, b'a', b'b', b'c', 0x02, 0x01, 0x05]);
    }

    #[test]
    fn lee_oids_y_longitudes_largas() {
        let oid = leer(&[0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x07, 0x01]).unwrap();
        assert_eq!(oid.oid().unwrap(), "1.2.840.113549.1.7.1");
        let mut largo = vec![0x04, 0x82, 0x01, 0x00];
        largo.extend([7u8; 256]);
        let e = leer(&largo).unwrap();
        assert_eq!(e.valor.len(), 256);
        assert_eq!(e.a_der(), largo);
    }

    #[test]
    fn rechaza_datos_rotos() {
        assert!(leer(&[0x30, 0x05, 0x02]).is_err());
        assert!(leer(&[0x30, 0x80, 0x02, 0x01, 0x05]).is_err());
        assert!(leer(&[0x04, 0x80, 0x00, 0x00]).is_err());
        assert!(leer(&[0x02, 0x01, 0xff]).unwrap().entero().is_err());
        let mut profundo = Vec::new();
        for _ in 0..100 {
            profundo.extend([0x30, 0x80]);
        }
        assert!(leer(&profundo).is_err());
    }
}
