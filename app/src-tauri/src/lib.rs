//! Aplicación de escritorio de Factora.
//!
//! Adaptador fino: prepara el almacén de empresas, guarda el [`Estado`] en Tauri y expone los
//! casos de uso como comandos. Ninguna regla de negocio vive aquí.

mod comandos;
mod estado;

use std::path::PathBuf;
use std::sync::Arc;

use factora_app::{EnvioMultiempresa, GestorEmpresas, RelojSistema};
use factora_db::AlmacenSqlite;
use tauri::{Emitter, Manager};

use crate::comandos::{
    agentes, articulos, bancos, catalogos, clientes, configuracion, correo, documentos, edicion, empresas, fiscal,
    impresion, informes, multiempresa, proveedores, utilidades, verifactu, remesas, etiquetas, variantes,
};
use crate::comandos::{certificados, importacion};
use crate::estado::Estado;

/// Variable de entorno para usar otro directorio de empresas (pruebas…). La misma que el MCP.
const VARIABLE_DATOS: &str = "FACTORA_DATOS";

/// Segundos entre cada paso del envío automático a la AEAT (barato si no hay nada pendiente).
const PERIODO_ENVIO_AUTOMATICO: std::time::Duration = std::time::Duration::from_secs(5);

/// Hilo de segundo plano: cada pocos segundos da un paso del envío automático de **todas** las
/// empresas (solo trabaja en las que lo tienen activado y les toca; hoy, solo al entorno de pruebas
/// de la AEAT). La empresa abierta se revisa siempre; las demás según su planificación, así que no
/// se abren cientos de bases en cada vuelta.
fn envio_automatico(app: tauri::AppHandle) {
    let _ = std::thread::Builder::new().name("envio-aeat".into()).spawn(move || {
        loop {
            std::thread::sleep(PERIODO_ENVIO_AUTOMATICO);
            let estado = app.state::<Estado>();
            let abierta = estado.app().ok().and_then(|a| a.empresa.obtener().ok()).map(|e| e.codigo);
            // Los fallos quedan anotados en el propio envío y los muestra el aviso de la interfaz.
            let _ = estado.envio_empresas.paso(abierta.as_deref());
        }
    });
}

/// Segundos entre cada comprobación de si toca la copia programada (barato: lee un fichero pequeño).
const PERIODO_COPIA_PROGRAMADA: std::time::Duration = std::time::Duration::from_secs(60);

/// Hilo de segundo plano: hace la copia de seguridad programada de todas las empresas cuando toca
/// según los ajustes globales (desactivada por omisión). Si hay otra operación sobre varias
/// empresas en marcha, espera a la siguiente comprobación. Avisa a la interfaz con el evento
/// `copias-programadas` al terminar.
fn copia_programada(app: tauri::AppHandle) {
    let _ = std::thread::Builder::new().name("copia-programada".into()).spawn(move || {
        loop {
            std::thread::sleep(PERIODO_COPIA_PROGRAMADA);
            let estado = app.state::<Estado>();
            let Ok(_en_marcha) = estado.masiva.try_lock() else { continue };
            let ahora = chrono::Local::now().naive_local();
            // Un fallo (ajustes ilegibles, disco lleno…) se reintentará en la siguiente vuelta.
            if let Ok(Some(informe)) = estado.empresas.ejecutar_copia_programada(ahora, false, &factora_app::sin_progreso) {
                let _ = app.emit("copias-programadas", (informe.correctas, informe.fallidas));
            }
        }
    });
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let datos = app.path().app_data_dir()?;
            let directorio = std::env::var_os(VARIABLE_DATOS)
                .filter(|r| !r.is_empty())
                .map_or_else(|| datos.join("empresas"), PathBuf::from);
            let almacen = AlmacenSqlite::new(&directorio)
                .map_err(|e| format!("no se puede preparar el directorio de empresas {}: {e}", directorio.display()))?;
            let certificados = factora_certificados::gestor(directorio.join("certificados"))
                .map_err(|e| format!("no se puede preparar el almacén de certificados: {e}"))?;
            let ultima = directorio.join("ultima-empresa");
            let empresas = GestorEmpresas::new(Arc::new(almacen))
                .con_maquetador(Arc::new(factora_print::MaquetadorTypst))
                .con_enviador_correo(Arc::new(factora_correo::EnviadorLettre))
                .con_envio_aeat(certificados.clone(), Arc::new(factora_aeat::ClienteHttpsAeat::new()));
            let envio_empresas = EnvioMultiempresa::new(empresas.clone(), Arc::new(RelojSistema));
            app.manage(Estado::new(empresas, certificados, envio_empresas, ultima));
            envio_automatico(app.handle().clone());
            copia_programada(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            empresas::listar_empresas,
            empresas::siguiente_codigo_empresa,
            empresas::crear_empresa,
            empresas::abrir_empresa,
            empresas::cerrar_empresa,
            empresas::empresa_actual,
            empresas::actualizar_empresa,
            clientes::listar_clientes,
            clientes::obtener_cliente,
            clientes::siguiente_codigo_cliente,
            clientes::crear_cliente,
            clientes::actualizar_cliente,
            clientes::borrar_cliente,
            documentos::listar_documentos,
            documentos::obtener_documento,
            documentos::crear_documento,
            documentos::actualizar_documento,
            documentos::emitir_documento,
            documentos::borrar_documento,
            documentos::anular_documento,
            documentos::convertir_documentos,
            documentos::rectificar_documento,
            documentos::marcar_plazo,
            documentos::recibir_pedido,
            documentos::series_documento,
            documentos::propuesta_cliente,
            documentos::calcular_totales,
            impresion::imprimir_documento,
            impresion::plantilla_impresion,
            impresion::guardar_plantilla_impresion,
            impresion::restablecer_plantilla_impresion,
            verifactu::registros_verifactu,
            verifactu::verificar_verifactu,
            informes::catalogo_informes,
            informes::generar_informe,
            informes::exportar_informe,
            correo::configuracion_correo,
            correo::configurar_correo,
            correo::enviar_documento_correo,
            correo::redactar_correo,
            correo::mensajes_correo,
            correo::enviar_pendientes_correo,
            correo::borrar_mensaje_correo,
            correo::plantilla_correo,
            correo::guardar_plantilla_correo,
            articulos::listar_articulos,
            articulos::obtener_articulo,
            articulos::crear_articulo,
            articulos::actualizar_articulo,
            articulos::borrar_articulo,
            articulos::recalcular_articulo,
            articulos::propuesta_linea,
            proveedores::listar_proveedores,
            proveedores::obtener_proveedor,
            proveedores::siguiente_codigo_proveedor,
            proveedores::crear_proveedor,
            proveedores::actualizar_proveedor,
            proveedores::borrar_proveedor,
            proveedores::propuesta_proveedor,
            agentes::listar_agentes,
            agentes::obtener_agente,
            agentes::siguiente_codigo_agente,
            agentes::crear_agente,
            agentes::actualizar_agente,
            agentes::borrar_agente,
            catalogos::listar_formas_pago,
            catalogos::crear_forma_pago,
            catalogos::actualizar_forma_pago,
            catalogos::borrar_forma_pago,
            catalogos::obtener_lista,
            catalogos::guardar_lista,
            edicion::editar_precios,
            edicion::editar_comisiones,
            edicion::editar_agentes_por_ruta,
            edicion::editar_existencias_a_cero,
            fiscal::libro_fiscal,
            fiscal::modelo_303,
            fiscal::guardar_303,
            fiscal::modelo_130,
            fiscal::guardar_130,
            fiscal::liquidaciones_fiscales,
            fiscal::borrar_liquidacion,
            fiscal::modelo_111,
            fiscal::modelo_115,
            fiscal::modelo_347,
            fiscal::terceros_superan,
            fiscal::modelo_390,
            fiscal::modelo_180,
            fiscal::modelo_190,
            fiscal::reordenar_gastos,
            fiscal::ruta_exportacion,
            fiscal::exportar_libro_fiscal,
            fiscal::ruta_fichero_modelo,
            fiscal::exportar_fichero_modelo,
            fiscal::ruta_impreso_fiscal,
            fiscal::exportar_impreso_fiscal,
            fiscal::listar_bienes,
            fiscal::crear_bien,
            fiscal::actualizar_bien,
            fiscal::borrar_bien,
            fiscal::cuadro_bien,
            fiscal::libro_bienes,
            bancos::listar_cuentas_bancarias,
            bancos::obtener_cuenta_bancaria,
            bancos::crear_cuenta_bancaria,
            bancos::actualizar_cuenta_bancaria,
            bancos::borrar_cuenta_bancaria,
            bancos::listar_apuntes,
            bancos::crear_apunte,
            bancos::actualizar_apunte,
            bancos::borrar_apunte,
            bancos::saldo_cuenta,
            bancos::extracto_cuenta,
            bancos::conceptos_bancarios,
            bancos::cobrar_plazo_en_cuenta,
            utilidades::hacer_copia,
            utilidades::listar_copias,
            utilidades::leer_copia,
            utilidades::restaurar_copia,
            utilidades::optimizar_base,
            utilidades::borrar_rango_documentos,
            utilidades::estado_ejercicios,
            utilidades::archivar_ejercicio,
            utilidades::cambiar_ejercicio_en_curso,
            multiempresa::copiar_todas_empresas,
            multiempresa::ajustes_copias,
            multiempresa::guardar_ajustes_copias,
            multiempresa::ejecutar_copia_programada,
            multiempresa::campos_csv_empresas,
            multiempresa::analizar_csv_empresas,
            multiempresa::importar_csv_empresas,
            multiempresa::importar_todas_factucont,
            multiempresa::impuestos_pendientes,
            multiempresa::cerrar_ejercicio_en_empresas,
            multiempresa::copiar_configuracion,
            configuracion::obtener_configuracion,
            configuracion::actualizar_configuracion,
            configuracion::restablecer_configuracion,
            configuracion::aviso_albaranes,
            configuracion::normalizar_codigo_barras,
            configuracion::svg_codigo_barras,
            documentos::siguiente_numero_documento,
            documentos::acciones_documento,
            documentos::facturar_documentos,
            importacion::analizar_factucont,
            importacion::importar_factucont,
            importacion::campos_csv,
            importacion::analizar_csv,
            importacion::importar_csv,
            impresion::vista_previa_plantilla,
            impresion::abrir_fichero,
            verifactu::qr_verifactu,
            verifactu::vista_previa_envio_aeat,
            verifactu::enviar_registros_aeat,
            verifactu::envios_aeat,
            verifactu::buscar_envios_aeat,
            verifactu::buscar_registros_verifactu,
            verifactu::situaciones_aeat,
            verifactu::estado_envio_automatico,
            verifactu::envio_todas_empresas,
            verifactu::registros_con_problemas_aeat,
            verifactu::subsanar_registro_aeat,
            verifactu::declaracion_responsable,
            verifactu::exportar_declaracion_responsable,
            remesas::recibos_pendientes,
            remesas::imprimir_recibos,
            remesas::generar_remesa,
            remesas::listar_remesas,
            remesas::obtener_remesa,
            remesas::guardar_xml_remesa,
            remesas::deshacer_remesa,
            remesas::identificador_acreedor,
            remesas::recibos_manuales,
            remesas::crear_recibo_manual,
            remesas::actualizar_recibo_manual,
            remesas::borrar_recibo_manual,
            remesas::motivos_devolucion,
            remesas::listar_devoluciones,
            remesas::registrar_devolucion,
            remesas::importar_devoluciones,
            remesas::anular_devolucion,
            etiquetas::etiquetas_correspondencia,
            etiquetas::etiquetas_articulos,
            etiquetas::imprimir_etiquetas_correspondencia,
            etiquetas::imprimir_etiquetas_articulos,
            variantes::obtener_configuracion_variantes,
            variantes::actualizar_configuracion_variantes,
            variantes::obtener_variantes_articulo,
            variantes::guardar_variantes_articulo,
            variantes::existencias_variantes,
            variantes::componer_codigo_variante,
            variantes::leer_codigo_variante,
            variantes::trazabilidad_articulo,
            variantes::listar_lotes,
            variantes::guardar_lote,
            variantes::borrar_lote,
            variantes::siguiente_lote,
            variantes::lotes_disponibles,
            variantes::caducidades_lotes,
            variantes::trazar_lote,
            certificados::listar_certificados,
            certificados::certificados_empresa,
            certificados::resumen_caducidades_certificados,
            certificados::usos_certificados,
            certificados::importar_carpeta_certificados,
            certificados::certificados_en_bloque,
            certificados::llavero_disponible,
            certificados::importar_certificado,
            certificados::eliminar_certificado,
            certificados::recordar_clave_certificado,
            certificados::comprobar_certificado,
        ])
        .run(tauri::generate_context!())
        .expect("error al ejecutar Factora");
}
