//! Ejercicios: archivar (cerrar) un ejercicio y cambiar el ejercicio en curso.
//! Ver la diferencia intencionada con FactuCont en [`factora_core::ejercicio`].

use std::sync::Arc;

use factora_core::documento::Documento;
use factora_core::ejercicio::{EjercicioCerrado, EstadoEjercicios};
use factora_core::empresa::DatosEmpresa;

use crate::copias::ServicioMantenimiento;
use crate::error::{ErrorApp, ErrorRepositorio};
use crate::reglas::ReglaDocumentos;
use crate::reloj::Reloj;
use crate::RepositorioEmpresa;

/// Puerto: ejercicios cerrados de la empresa. Es también la consulta que usa
/// [`ReglaEjercicioCerrado`] para proteger los documentos de esos años.
pub trait RepositorioEjercicios: Send + Sync {
    fn ejercicios_cerrados(&self) -> Result<Vec<EjercicioCerrado>, ErrorRepositorio>;
    fn cerrar_ejercicio(&self, cierre: &EjercicioCerrado) -> Result<(), ErrorRepositorio>;
    /// Años con algún documento.
    fn ejercicios_con_documentos(&self) -> Result<Vec<i32>, ErrorRepositorio>;
}

#[derive(Clone)]
pub struct ServicioEjercicios {
    ejercicios: Arc<dyn RepositorioEjercicios>,
    empresa: Arc<dyn RepositorioEmpresa>,
    mantenimiento: ServicioMantenimiento,
    reloj: Arc<dyn Reloj>,
}

impl ServicioEjercicios {
    pub fn new(
        ejercicios: Arc<dyn RepositorioEjercicios>,
        empresa: Arc<dyn RepositorioEmpresa>,
        mantenimiento: ServicioMantenimiento,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self { ejercicios, empresa, mantenimiento, reloj }
    }

    pub fn estado(&self) -> Result<EstadoEjercicios, ErrorApp> {
        let mut con_documentos = self.ejercicios.ejercicios_con_documentos()?;
        con_documentos.sort_unstable_by(|a, b| b.cmp(a));
        con_documentos.dedup();
        let mut cerrados = self.ejercicios.ejercicios_cerrados()?;
        cerrados.sort_by_key(|c| c.ejercicio);
        Ok(EstadoEjercicios { en_curso: self.empresa()?.ejercicio, con_documentos, cerrados })
    }

    /// Hace una copia de seguridad (marcada con el ejercicio) y cierra el ejercicio: sus
    /// documentos ya no se pueden crear, modificar ni borrar. Los cobros sí se pueden marcar.
    pub fn archivar(&self, ejercicio: i32, destino_copia: Option<&str>) -> Result<EjercicioCerrado, ErrorApp> {
        let estado = self.estado()?;
        if estado.cerrado(ejercicio) {
            return Err(no_permitido(format!("el ejercicio {ejercicio} ya está archivado")));
        }
        if ejercicio >= estado.en_curso {
            return Err(no_permitido(format!(
                "solo se archivan ejercicios anteriores al ejercicio en curso ({}): cámbialo antes",
                estado.en_curso
            )));
        }
        let copia = self.mantenimiento.copia(destino_copia, Some(ejercicio))?;
        let cierre = EjercicioCerrado { ejercicio, fecha: self.reloj.hoy(), copia: copia.ruta };
        self.ejercicios.cerrar_ejercicio(&cierre)?;
        Ok(cierre)
    }

    /// Cambia el ejercicio en curso de la empresa (no puede ser uno archivado).
    pub fn cambiar_en_curso(&self, ejercicio: i32) -> Result<DatosEmpresa, ErrorApp> {
        if self.estado()?.cerrado(ejercicio) {
            return Err(no_permitido(format!("el ejercicio {ejercicio} está archivado")));
        }
        let datos = DatosEmpresa { ejercicio, ..self.empresa()? }.validar()?;
        self.empresa.guardar_empresa(&datos)?;
        Ok(datos)
    }

    fn empresa(&self) -> Result<DatosEmpresa, ErrorApp> {
        self.empresa.obtener_empresa()?.ok_or(ErrorApp::NoEncontrado { entidad: "empresa", id: 0 })
    }
}

/// Impide crear, modificar o borrar documentos de un ejercicio cerrado.
pub struct ReglaEjercicioCerrado {
    ejercicios: Arc<dyn RepositorioEjercicios>,
}

impl ReglaEjercicioCerrado {
    pub fn new(ejercicios: Arc<dyn RepositorioEjercicios>) -> Self {
        Self { ejercicios }
    }

    /// Mensaje de error si el documento pertenece a un ejercicio cerrado.
    pub fn comprobar_documento(&self, doc: &Documento) -> Result<(), ErrorApp> {
        let cerrados = self.ejercicios.ejercicios_cerrados()?;
        match [doc.ejercicio, doc.datos.ejercicio()].into_iter().find(|e| cerrados.iter().any(|c| c.ejercicio == *e)) {
            Some(e) => Err(no_permitido(format!(
                "el ejercicio {e} está archivado: no se pueden crear, modificar ni borrar sus documentos"
            ))),
            None => Ok(()),
        }
    }
}

impl ReglaDocumentos for ReglaEjercicioCerrado {
    fn comprobar(&self, anterior: Option<&Documento>, nuevo: Option<&Documento>) -> Result<(), ErrorApp> {
        anterior.into_iter().chain(nuevo).try_for_each(|d| self.comprobar_documento(d))
    }
}

fn no_permitido(mensaje: String) -> ErrorApp {
    ErrorApp::NoPermitido { mensaje }
}

#[cfg(test)]
mod tests {
    use factora_core::documento::{DatosDocumento, Linea, TipoDocumento};
    use rust_decimal_macros::dec;

    use super::*;
    use crate::pruebas::{app_y_repositorios, fecha_de};

    fn albaran(anio: i32) -> DatosDocumento {
        let mut d = DatosDocumento::nuevo(TipoDocumento::Albaran, fecha_de(anio, 3, 1));
        d.tercero.nombre = "Cliente".into();
        d.lineas = vec![Linea { descripcion: "Algo".into(), precio: dec!(10), iva: dec!(21), ..Default::default() }];
        d
    }

    #[test]
    fn archivar_hace_copia_y_bloquea_los_documentos_del_ano() {
        let (app, repos) = app_y_repositorios();
        let viejo = app.documentos.crear(albaran(2025), true).unwrap();
        let mut f = albaran(2025);
        f.tipo = TipoDocumento::Factura;
        f.tercero.nif = "75546719E".into();
        let f = app.documentos.crear(f, true).unwrap();
        app.documentos.crear(albaran(2026), true).unwrap();
        assert_eq!(app.ejercicios.estado().unwrap().con_documentos, [2026, 2025]);

        let cierre = app.ejercicios.archivar(2025, Some("/copias/2025.factora")).unwrap();
        assert_eq!((cierre.ejercicio, cierre.copia.as_str()), (2025, "/copias/2025.factora"));
        assert_eq!(repos.copias.lock().unwrap()[0].1.ejercicio, Some(2025));
        assert!(app.ejercicios.estado().unwrap().cerrado(2025));

        let bloqueado = |r: Result<_, ErrorApp>| matches!(r, Err(ErrorApp::NoPermitido { mensaje }) if mensaje.contains("2025"));
        assert!(bloqueado(app.documentos.crear(albaran(2025), true)));
        assert!(bloqueado(app.documentos.actualizar(viejo.id, albaran(2025))));
        let mut borrador = albaran(2026);
        borrador.tipo = TipoDocumento::Factura;
        let borrador = app.documentos.crear(borrador, false).unwrap();
        let mut a_2025 = albaran(2025);
        a_2025.tipo = TipoDocumento::Factura;
        assert!(bloqueado(app.documentos.actualizar(borrador.id, a_2025)), "tampoco se puede mover un documento a 2025");
        assert!(bloqueado(app.documentos.borrar(viejo.id).map(|_| viejo.clone())));
        assert!(bloqueado(app.documentos.anular(f.id, "error")));
        assert!(app.documentos.marcar_plazo(f.id, 1, true).is_ok(), "los cobros de un ejercicio archivado se pueden registrar");
        assert!(app.documentos.crear(albaran(2026), true).is_ok());
    }

    #[test]
    fn reglas_de_archivado_y_ejercicio_en_curso() {
        let (app, _) = app_y_repositorios();
        assert!(matches!(app.ejercicios.archivar(2026, None), Err(ErrorApp::NoPermitido { .. })), "es el ejercicio en curso");
        app.ejercicios.archivar(2024, None).unwrap();
        assert!(matches!(app.ejercicios.archivar(2024, None), Err(ErrorApp::NoPermitido { .. })));
        assert!(matches!(app.ejercicios.cambiar_en_curso(2024), Err(ErrorApp::NoPermitido { .. })));
        assert!(matches!(app.ejercicios.cambiar_en_curso(1999), Err(ErrorApp::Validacion { .. })));
        assert_eq!(app.ejercicios.cambiar_en_curso(2027).unwrap().ejercicio, 2027);
        assert_eq!(app.empresa.obtener().unwrap().ejercicio, 2027);
        app.ejercicios.archivar(2026, None).unwrap();
        assert_eq!(app.ejercicios.estado().unwrap().cerrados.iter().map(|c| c.ejercicio).collect::<Vec<_>>(), [2024, 2026]);
    }
}
