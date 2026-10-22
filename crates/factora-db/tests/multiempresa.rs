//! Operaciones sobre varias empresas con ficheros SQLite reales en una carpeta temporal.

use std::cell::RefCell;
use std::path::Path;
use std::sync::Arc;

use chrono::{NaiveDate, NaiveDateTime};
use factora_app::{AccionEmpresaCsv, Avance, GestorEmpresas, OpcionesEmpresasCsv, sin_progreso};
use factora_core::copias_programadas::{AjustesCopias, FrecuenciaCopia};
use factora_core::empresa::DatosEmpresa;
use factora_db::AlmacenSqlite;

fn gestor(dir: &Path) -> GestorEmpresas {
    GestorEmpresas::new(Arc::new(AlmacenSqlite::new(dir).unwrap()))
}

fn crear(gestor: &GestorEmpresas, nombre: &str, nif: &str) {
    gestor.crear(DatosEmpresa { nombre: nombre.into(), nif: nif.into(), ejercicio: 2026, ..Default::default() }).unwrap();
}

fn tres_empresas(dir: &Path) -> GestorEmpresas {
    let g = gestor(dir);
    crear(&g, "ACME", "12345671F");
    crear(&g, "Beta", "B12345674");
    crear(&g, "Gamma", "A58818501");
    g
}

fn ficheros_de_copia(dir: &Path) -> Vec<String> {
    let mut nombres: Vec<String> = std::fs::read_dir(dir.join("copias"))
        .map(|d| d.filter_map(Result::ok).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    nombres.sort();
    nombres
}

fn dia(d: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 10, d).unwrap().and_hms_opt(15, 0, 0).unwrap()
}

#[test]
fn copia_de_todas_las_empresas_con_progreso_y_sin_pisar_copias_anteriores() {
    let dir = tempfile::tempdir().unwrap();
    let g = tres_empresas(dir.path());
    let avances = RefCell::new(Vec::<Avance>::new());
    let informe = g.copiar_todas(None, &|a| avances.borrow_mut().push(a.clone())).unwrap();
    assert_eq!((informe.correctas, informe.fallidas, informe.programada), (3, 0, false));
    assert_eq!(informe.empresas[1].copia.as_ref().unwrap().manifiesto.empresa.nombre, "Beta");
    let avances = avances.into_inner();
    assert_eq!(avances.len(), 4, "uno antes de cada empresa y uno al terminar");
    assert_eq!((avances[0].hecho, avances[0].total, avances[0].empresa.as_str()), (0, 3, "00001 · ACME"));
    assert_eq!((avances[3].hecho, avances[3].total), (3, 3));
    assert_eq!(ficheros_de_copia(dir.path()).len(), 3);

    // Otra vez, en el mismo segundo: las anteriores siguen y las nuevas llevan otro nombre.
    g.copiar_todas(Some(&["00002".to_string()]), &sin_progreso).unwrap();
    g.copiar_todas(Some(&["00002".to_string()]), &sin_progreso).unwrap();
    let nombres = ficheros_de_copia(dir.path());
    assert_eq!(nombres.len(), 5);
    assert_eq!(nombres.iter().filter(|n| n.starts_with("00002-")).count(), 3);
    assert_eq!(g.listar_copias(None).unwrap().len(), 5);
    // La lista pone la más reciente primero también cuando coinciden en el segundo.
    let de_beta: Vec<String> = g.listar_copias(None).unwrap().into_iter().filter(|c| c.manifiesto.empresa.codigo == "00002").map(|c| c.ruta).collect();
    assert!(de_beta[0].ends_with("-3.factora") || de_beta[0].ends_with("-2.factora"), "{de_beta:?}");
}

#[test]
fn copiar_empresas_que_no_existen_es_un_error_y_no_copia_nada() {
    let dir = tempfile::tempdir().unwrap();
    let g = tres_empresas(dir.path());
    assert!(g.copiar_todas(Some(&["00009".to_string()]), &sin_progreso).is_err());
    assert!(ficheros_de_copia(dir.path()).is_empty());
}

#[test]
fn copias_programadas_solo_cuando_toca_y_podan_unicamente_las_programadas() {
    let dir = tempfile::tempdir().unwrap();
    let g = tres_empresas(dir.path());
    // Desactivadas por omisión: nunca toca.
    assert_eq!(g.ejecutar_copia_programada(dia(1), false, &sin_progreso).unwrap(), None);
    assert!(ficheros_de_copia(dir.path()).is_empty());

    let manual = g.copiar_todas(Some(&["00001".to_string()]), &sin_progreso).unwrap().empresas[0].copia.clone().unwrap().ruta;
    let ajustes = g
        .guardar_ajustes_copias(AjustesCopias { activadas: true, frecuencia: FrecuenciaCopia::Diaria, conservar: 2, ..Default::default() })
        .unwrap();
    assert_eq!(ajustes.ultima, None);

    let primera = g.ejecutar_copia_programada(dia(1), false, &sin_progreso).unwrap().expect("tocaba");
    assert!(primera.programada);
    assert_eq!((primera.correctas, primera.fallidas, primera.podadas.len()), (3, 0, 0));
    assert!(primera.empresas[0].copia.as_ref().unwrap().ruta.contains("-programada"));
    let guardados = g.ajustes_copias().unwrap();
    assert_eq!((guardados.ultima, guardados.ultima_correctas, guardados.ultima_fallidas), (Some(dia(1)), 3, 0));

    // El mismo día no vuelve a tocar; al día siguiente sí, y así hasta pasar de las que se conservan.
    assert_eq!(g.ejecutar_copia_programada(dia(1), false, &sin_progreso).unwrap(), None);
    g.ejecutar_copia_programada(dia(2), false, &sin_progreso).unwrap().unwrap();
    let tercera = g.ejecutar_copia_programada(dia(3), false, &sin_progreso).unwrap().unwrap();
    assert_eq!(tercera.podadas.len(), 3, "una antigua de cada empresa: {:?}", tercera.podadas);
    assert!(tercera.errores_poda.is_empty());

    let copias = g.listar_copias(None).unwrap();
    for codigo in ["00001", "00002", "00003"] {
        let programadas = copias.iter().filter(|c| c.manifiesto.empresa.codigo == codigo && c.manifiesto.programada).count();
        assert_eq!(programadas, 2, "{codigo}");
    }
    assert!(Path::new(&manual).exists(), "la copia manual no se poda nunca");
    // Con forzar se hace aunque no toque.
    assert!(g.ejecutar_copia_programada(dia(3), true, &sin_progreso).unwrap().is_some());
}

#[test]
fn los_ajustes_se_validan_y_no_dejan_cambiar_la_ultima_vez_desde_fuera() {
    let dir = tempfile::tempdir().unwrap();
    let g = tres_empresas(dir.path());
    assert!(g.guardar_ajustes_copias(AjustesCopias { conservar: 0, ..Default::default() }).is_err());
    assert!(g.guardar_ajustes_copias(AjustesCopias { hora: 30, ..Default::default() }).is_err());
    g.guardar_ajustes_copias(AjustesCopias { activadas: true, ..Default::default() }).unwrap();
    g.ejecutar_copia_programada(dia(5), false, &sin_progreso).unwrap();
    let cambiados = g
        .guardar_ajustes_copias(AjustesCopias { activadas: true, conservar: 9, ultima: Some(dia(20)), ..Default::default() })
        .unwrap();
    assert_eq!((cambiados.conservar, cambiados.ultima), (9, Some(dia(5))));
}

#[test]
fn el_borrado_de_copias_programadas_rechaza_lo_que_no_lo_es() {
    use factora_app::AlmacenEmpresas;
    let dir = tempfile::tempdir().unwrap();
    let g = tres_empresas(dir.path());
    let manual = g.copiar_todas(Some(&["00001".to_string()]), &sin_progreso).unwrap().empresas[0].copia.clone().unwrap().ruta;
    let almacen = AlmacenSqlite::new(dir.path()).unwrap();
    let archivo = almacen.copias().unwrap();
    assert!(archivo.borrar_copia_programada(Path::new(&manual)).unwrap_err().0.contains("no es una copia programada"));
    let fuera = dir.path().join("otra.factora");
    std::fs::copy(&manual, &fuera).unwrap();
    assert!(archivo.borrar_copia_programada(&fuera).unwrap_err().0.contains("no está en la carpeta de copias"));
    assert!(Path::new(&manual).exists() && fuera.exists());
}

const CSV: &str = "Nombre;NIF;Código postal;Población;Correo\n\
    Ferretería Sol;12345671F;21240;Aroche;sol@example.com\n\
    Panadería Luna;B12345674;;;\n\
    Repetida en el fichero;B12345674;;;\n\
    Sin NIF válido;1234;;;\n\
    Otra más;A58818501;;;\n";

#[test]
fn alta_de_empresas_desde_un_csv_sin_duplicar_ni_pisar() {
    let dir = tempfile::tempdir().unwrap();
    let g = gestor(dir.path());
    crear(&g, "Ya existente", "A58818501");
    let opciones = OpcionesEmpresasCsv { ejercicio: Some(2026), ..Default::default() };

    let vista = g.analizar_csv_empresas(CSV.as_bytes(), &opciones).unwrap();
    assert_eq!((vista.resumen.filas, vista.resumen.nuevas, vista.resumen.duplicadas, vista.resumen.rechazadas), (5, 2, 2, 1));
    assert_eq!(vista.columnas, ["nombre", "nif", "codigo_postal", "poblacion", "email"]);
    assert_eq!(vista.filas[0].codigo, "00002", "el siguiente libre: 00001 es la existente");
    assert_eq!(vista.filas[1].codigo, "00003");
    let duplicada = vista.problemas.iter().find(|f| f.linea == 4).unwrap();
    assert_eq!(duplicada.accion, AccionEmpresaCsv::Duplicada);
    assert!(duplicada.motivo.contains("línea 3"), "{}", duplicada.motivo);
    let ya_existe = vista.problemas.iter().find(|f| f.linea == 6).unwrap();
    assert!(ya_existe.motivo.contains("00001"), "{}", ya_existe.motivo);
    let mala = vista.problemas.iter().find(|f| f.linea == 5).unwrap();
    assert_eq!((mala.accion, mala.nombre.as_str(), mala.nif.as_str()), (AccionEmpresaCsv::Rechazada, "Sin NIF válido", "1234"));
    assert_eq!(g.listar().unwrap().len(), 1, "analizar no crea nada");

    let informe = g.importar_csv_empresas(CSV.as_bytes(), &opciones, &sin_progreso).unwrap();
    assert_eq!((informe.resumen.nuevas, informe.creadas.len(), informe.problemas.len()), (2, 2, 3));
    let empresas = g.listar().unwrap();
    assert_eq!(empresas.iter().map(|e| e.nombre.as_str()).collect::<Vec<_>>(), ["Ya existente", "Ferretería Sol", "Panadería Luna"]);
    assert_eq!(g.abrir("00002").unwrap().empresa.obtener().unwrap().email, "sol@example.com");

    // Importar otra vez el mismo fichero no duplica nada.
    let otra = g.importar_csv_empresas(CSV.as_bytes(), &opciones, &sin_progreso).unwrap();
    assert_eq!((otra.resumen.nuevas, otra.resumen.duplicadas), (0, 4));
    assert_eq!(g.listar().unwrap().len(), 3);
}

#[test]
fn los_codigos_del_csv_se_respetan_y_los_repetidos_se_rechazan() {
    let dir = tempfile::tempdir().unwrap();
    let g = gestor(dir.path());
    crear(&g, "Primera", "12345671F");
    let csv = "codigo;nombre;nif\n;Automática;B12345674\n00002;Pide el 2;A58818501\n00001;Pide el 1;B58818501\n";
    let vista = g.analizar_csv_empresas(csv.as_bytes(), &OpcionesEmpresasCsv { ejercicio: Some(2026), ..Default::default() }).unwrap();
    let codigos: Vec<&str> = vista.filas.iter().map(|f| f.codigo.as_str()).collect();
    // La automática no ocupa el 2 que el fichero pide más abajo; el 1 ya existe.
    assert_eq!(codigos, ["00003", "00002", ""]);
    assert!(vista.filas[2].motivo.contains("00001"), "{}", vista.filas[2].motivo);
}

#[test]
fn el_listado_de_empresas_trae_ejercicio_y_ultima_modificacion() {
    let dir = tempfile::tempdir().unwrap();
    let g = tres_empresas(dir.path());
    let empresas = g.listar().unwrap();
    assert!(empresas.iter().all(|e| e.ejercicio == 2026));
    let ahora = chrono::Local::now().naive_local();
    for e in &empresas {
        let m = e.modificada.expect("el almacén la rellena");
        assert!((ahora - m).num_seconds().abs() < 120, "{m}");
    }
    // Listar no cuenta como modificar: la fecha no cambia por abrir las bases para leerlas.
    let antes = empresas[0].modificada;
    std::thread::sleep(std::time::Duration::from_millis(1100));
    assert_eq!(g.listar().unwrap()[0].modificada, antes);
}

/// Medición con 200 empresas vacías (no es una prueba de corrección: se ejecuta a mano con
/// `cargo test -p factora-db --test multiempresa -- --ignored --nocapture`).
#[test]
#[ignore = "medición: tarda unos segundos"]
fn mide_las_operaciones_con_200_empresas() {
    use std::time::Instant;
    let dir = tempfile::tempdir().unwrap();
    let g = gestor(dir.path());
    let t = Instant::now();
    for i in 0..200 {
        // NIF válido distinto para cada empresa: 8 dígitos y su letra de control.
        let numero = 10_000_000 + i;
        let letra = b"TRWAGMYFPDXBNJZSQVHLCKE"[(numero % 23) as usize] as char;
        crear(&g, &format!("Empresa {i:03}"), &format!("{numero}{letra}"));
    }
    println!("crear 200 empresas: {:?}", t.elapsed());

    let t = Instant::now();
    let n = g.listar().unwrap().len();
    println!("listar {n}: {:?}", t.elapsed());

    let t = Instant::now();
    let informe = g.copiar_todas(None, &sin_progreso).unwrap();
    println!("copiar todas ({} bien, {} mal): {:?}", informe.correctas, informe.fallidas, t.elapsed());

    let t = Instant::now();
    g.guardar_ajustes_copias(AjustesCopias { activadas: true, conservar: 2, ..Default::default() }).unwrap();
    for d in 1..=3 {
        g.ejecutar_copia_programada(dia(d), false, &sin_progreso).unwrap();
    }
    println!("3 copias programadas con poda: {:?}", t.elapsed());

    let t = Instant::now();
    let consulta = factora_app::SolicitudImpuestos { ejercicio: 2026, periodo: factora_core::fiscal::periodo::Periodo::T4, empresas: None };
    let impuestos = g.impuestos_pendientes(&consulta, &sin_progreso).unwrap();
    println!("impuestos del trimestre en {}: {:?}", impuestos.empresas.len(), t.elapsed());

    let t = Instant::now();
    let destinos: Vec<String> = (2..=200).map(|i| format!("{i:05}")).collect();
    let solicitud = factora_app::SolicitudCopiaConfiguracion {
        origen: "00001".to_string(),
        destinos,
        elementos: factora_app::ElementoConfiguracion::TODOS.to_vec(),
        actualizar_formas_pago: false,
        confirmar: true,
    };
    g.copiar_configuracion(&solicitud, &sin_progreso).unwrap();
    println!("copiar configuración a 199: {:?}", t.elapsed());
}
