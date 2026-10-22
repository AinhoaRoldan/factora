//! Operaciones sobre varias empresas a la vez, de extremo a extremo.

mod comun;

use serde_json::{Value, json};

async fn crear_empresa(s: &comun::Sesion, nombre: &str, nif: &str) {
    s.ok("empresas_crear", json!({"datos": {"nombre": nombre, "nif": nif, "ejercicio": 2026}})).await;
}

fn nombres(lista: &Value) -> Vec<String> {
    lista["elementos"].as_array().unwrap().iter().map(|e| e["nombre"].as_str().unwrap().to_string()).collect()
}

#[tokio::test]
async fn el_listado_de_empresas_trae_ejercicio_y_ultima_modificacion() {
    let s = comun::sin_empresa().await;
    crear_empresa(&s, "ACME", "12345671F").await;
    let lista = s.ok("empresas_listar", json!({})).await;
    assert_eq!(lista["elementos"][0]["ejercicio"], 2026);
    assert!(lista["elementos"][0]["modificada"].as_str().unwrap().starts_with("20"));
}

#[tokio::test]
async fn copias_de_todas_las_empresas_y_programadas() {
    let s = comun::sin_empresa().await;
    crear_empresa(&s, "ACME", "12345671F").await;
    crear_empresa(&s, "Beta", "B12345674").await;

    let informe = s.ok("copias_todas_hacer", json!({})).await;
    assert_eq!((informe["correctas"].clone(), informe["fallidas"].clone(), informe["programada"].clone()), (json!(2), json!(0), json!(false)));
    assert_eq!(informe["empresas"][1]["copia"]["manifiesto"]["empresa"]["nombre"], "Beta");
    // Una sola empresa y una que no existe.
    let una = s.ok("copias_todas_hacer", json!({"empresas": ["00002"]})).await;
    assert_eq!(una["correctas"], 1);
    assert_eq!(s.error("copias_todas_hacer", json!({"empresas": ["00009"]})).await["tipo"], "no_encontrado");
    assert_eq!(s.ok("copias_listar", json!({})).await["total"], 3, "no se pisa ninguna copia");

    // Programadas: desactivadas por omisión, se validan y se ejecutan solo si se pide o toca.
    let ajustes = s.ok("copias_programadas_obtener", json!({})).await;
    assert_eq!((ajustes["activadas"].clone(), ajustes["conservar"].clone()), (json!(false), json!(7)));
    assert_eq!(s.ok("copias_programadas_ejecutar", json!({})).await["ejecutada"], false);
    assert_eq!(s.error("copias_programadas_guardar", json!({"conservar": 0})).await["tipo"], "validacion");
    let guardados = s.ok("copias_programadas_guardar", json!({"activadas": true, "frecuencia": "semanal", "hora": 3, "conservar": 1})).await;
    assert_eq!((guardados["frecuencia"].clone(), guardados["hora"].clone()), (json!("semanal"), json!(3)));

    let forzada = s.ok("copias_programadas_ejecutar", json!({"forzar": true})).await;
    assert_eq!(forzada["ejecutada"], true);
    assert_eq!(forzada["informe"]["programada"], true);
    assert_eq!(forzada["informe"]["correctas"], 2);
    let segunda = s.ok("copias_programadas_ejecutar", json!({"forzar": true})).await;
    assert_eq!(segunda["informe"]["podadas"].as_array().unwrap().len(), 2, "se conserva 1 programada por empresa");
    let copias = s.ok("copias_listar", json!({})).await;
    let programadas = copias["elementos"].as_array().unwrap().iter().filter(|c| c["manifiesto"]["programada"] == true).count();
    assert_eq!((copias["total"].clone(), programadas), (json!(5), 2), "las 3 manuales siguen");
    assert!(s.ok("copias_programadas_obtener", json!({})).await["ultima"].is_string());
}

#[tokio::test]
async fn alta_de_empresas_desde_un_csv() {
    let s = comun::sin_empresa().await;
    crear_empresa(&s, "Ya existe", "12345671F").await;
    let contenido = "Nombre;NIF;Población\nPanadería Luna;B12345674;Aroche\nOtra con el mismo NIF;12345671F;\nSin NIF;;\n";
    let campos = s.ok("empresas_csv_campos", json!({})).await;
    assert_eq!(campos[0]["campo"], "nombre");

    let vista = s.ok("empresas_csv_analizar", json!({"contenido": contenido, "ejercicio": 2026})).await;
    assert_eq!(vista["resumen"], json!({"filas": 3, "nuevas": 1, "duplicadas": 1, "rechazadas": 1}));
    assert_eq!(vista["filas"][0]["codigo"], "00002");
    assert_eq!(s.ok("empresas_listar", json!({})).await["total"], 1, "analizar no crea nada");

    let informe = s.ok("empresas_csv_importar", json!({"contenido": contenido, "ejercicio": 2026})).await;
    assert_eq!(informe["creadas"][0]["nombre"], "Panadería Luna");
    assert_eq!(informe["problemas"].as_array().unwrap().len(), 2);
    assert_eq!(s.ok("empresas_listar", json!({})).await["total"], 2);
    assert_eq!(s.error("empresas_csv_analizar", json!({})).await["tipo"], "validacion");
    assert_eq!(s.error("empresas_csv_analizar", json!({"contenido": "telefono\n600"})).await["tipo"], "validacion");
}

#[tokio::test]
async fn importar_todas_las_empresas_de_una_carpeta_de_factucont() {
    let carpeta = tempfile::tempdir().unwrap();
    let raiz = factora_import::muestra::crear(carpeta.path()).unwrap();
    let raiz = raiz.to_str().unwrap();
    let s = comun::sin_empresa().await;

    // La muestra tiene dos empresas en EMPRESA.dbf, pero solo la 00001 tiene carpeta de datos.
    let informe = s.ok("importacion_ejecutar_todas", json!({"carpeta": raiz})).await;
    assert_eq!((informe["importadas"].clone(), informe["saltadas"].clone(), informe["fallidas"].clone()), (json!(1), json!(0), json!(1)));
    let acme = &informe["empresas"][0];
    assert_eq!((acme["estado"].clone(), acme["empresa"]["nombre"].clone()), (json!("importada"), json!("ACME")));
    assert!(acme["cifras"]["registros"].as_u64().unwrap() > 10);
    assert_eq!(informe["empresas"][1]["estado"], "fallida");
    assert_eq!(s.ok("empresas_listar", json!({})).await["total"], 1);

    // Repetir no duplica nada: ACME ya existe con ese NIF.
    let otra = s.ok("importacion_ejecutar_todas", json!({"carpeta": raiz})).await;
    assert_eq!((otra["importadas"].clone(), otra["saltadas"].clone()), (json!(0), json!(1)));
    assert!(otra["empresas"][0]["motivo"].as_str().unwrap().contains("00001"));
    assert_eq!(s.ok("empresas_listar", json!({})).await["total"], 1);

    // Pedir una empresa que la carpeta no tiene es un error; con incluir_existentes se crea otra.
    assert_eq!(s.error("importacion_ejecutar_todas", json!({"carpeta": raiz, "empresas": ["00099"]})).await["tipo"], "no_permitido");
    let duplicada = s.ok("importacion_ejecutar_todas", json!({"carpeta": raiz, "empresas": ["00001"], "incluir_existentes": true})).await;
    assert_eq!(duplicada["importadas"], 1);
    assert_eq!(s.ok("empresas_listar", json!({})).await["total"], 2);
}

#[tokio::test]
async fn impuestos_pendientes_de_todas_las_empresas() {
    let s = comun::con_empresa().await;
    s.ok("clientes_crear", json!({"datos": {"nombre": "Cliente 1", "nif": "75546719E"}})).await;
    let linea = |precio: &str| json!({"descripcion": "Concepto", "cantidad": "1", "precio": precio, "iva": "21"});
    s.ok("documentos_crear", json!({"datos": {"tipo": "factura", "fecha": "2026-01-15", "tercero": {"id": 1}, "lineas": [linea("1000")]}})).await;
    s.ok("documentos_crear", json!({"datos": {"tipo": "gasto", "fecha": "2026-02-15", "tercero": {"nombre": "Gestor", "nif": "22222222J"},
        "referencia_externa": "G-1", "epigrafe": 8, "condiciones": {"retencion": "15"}, "lineas": [linea("300")]}})).await;
    crear_empresa(&s, "Sociedad vacía SL", "B12345674").await;

    let informe = s.ok("impuestos_pendientes", json!({"ejercicio": 2026, "periodo": "1T"})).await;
    assert_eq!((informe["con_importe"].clone(), informe["con_error"].clone()), (json!(1), json!(0)));
    let acme = &informe["empresas"][0];
    let impuesto = |e: &Value, modelo: &str| e["impuestos"].as_array().unwrap().iter().find(|i| i["modelo"] == modelo).unwrap().clone();

    // Coincide con lo que calcula el modelo de la propia empresa.
    s.ok("empresas_abrir", json!({"codigo": "00001"})).await;
    let m303 = s.ok("fiscal_modelo_303", json!({"ejercicio": 2026, "periodo": "1T"})).await;
    assert_eq!(impuesto(acme, "303")["a_ingresar"], m303["a_ingresar"]);
    assert_eq!(impuesto(acme, "303")["a_ingresar"], "147.00");
    assert_eq!(impuesto(acme, "111")["a_ingresar"], "45.00");
    assert_eq!(acme["total_a_ingresar"].as_str().unwrap().parse::<f64>().unwrap(), 147.0 + 45.0 + impuesto(acme, "130")["a_ingresar"].as_str().unwrap().parse::<f64>().unwrap());
    assert_eq!(impuesto(acme, "303")["guardado"], false);

    // Una sociedad no presenta el 130; sin movimiento no hay nada que ingresar.
    let sociedad = &informe["empresas"][1];
    assert_eq!(impuesto(sociedad, "130")["aplica"], false);
    assert_eq!(impuesto(sociedad, "303")["con_importe"], false);

    // Solo consulta: no ha guardado ninguna liquidación; y se puede pedir solo algunas empresas.
    assert_eq!(s.ok("fiscal_liquidaciones", json!({"ejercicio": 2026})).await["total"], 0);
    let una = s.ok("impuestos_pendientes", json!({"ejercicio": 2026, "periodo": "1T", "empresas": ["00002"]})).await;
    assert_eq!(una["empresas"].as_array().unwrap().len(), 1);
    s.ok("fiscal_guardar_303", json!({"ejercicio": 2026, "periodo": "1T"})).await;
    let guardado = s.ok("impuestos_pendientes", json!({"ejercicio": 2026, "periodo": "1T", "empresas": ["00001"]})).await;
    assert_eq!(impuesto(&guardado["empresas"][0], "303")["guardado"], true);
    assert_eq!(s.error("impuestos_pendientes", json!({"ejercicio": 2026, "periodo": "0A"})).await["tipo"], "no_permitido");
}

#[tokio::test]
async fn cerrar_el_ejercicio_en_varias_empresas_pide_confirmacion() {
    let s = comun::sin_empresa().await;
    for (nombre, nif) in [("ACME", "12345671F"), ("Beta", "B12345674"), ("Gamma", "A58818501")] {
        crear_empresa(&s, nombre, nif).await;
    }
    s.ok("copias_todas_hacer", json!({})).await;
    let copias_antes = s.ok("copias_listar", json!({})).await["total"].as_u64().unwrap();

    assert_eq!(s.error("ejercicios_cerrar_empresas", json!({"ejercicio": 2025, "empresas": []})).await["tipo"], "no_permitido");

    // Sin confirmar solo se simula: no se archiva nada ni se hace ninguna copia.
    let simulado = s.ok("ejercicios_cerrar_empresas", json!({"ejercicio": 2025, "empresas": ["00001", "00002"]})).await;
    assert_eq!(simulado["simulado"], true);
    assert!(simulado["empresas"].as_array().unwrap().iter().all(|e| e["estado"] == "archivable"));
    s.ok("empresas_abrir", json!({"codigo": "00001"})).await;
    assert_eq!(s.ok("ejercicios_listar", json!({})).await["cerrados"], json!([]));
    assert_eq!(s.ok("copias_listar", json!({})).await["total"], copias_antes);

    // Confirmado: archiva las elegidas (con su copia) y deja la tercera como estaba.
    let hecho = s.ok("ejercicios_cerrar_empresas", json!({"ejercicio": 2025, "empresas": ["00001", "00002"], "confirmar": true})).await;
    assert_eq!((hecho["simulado"].clone(), hecho["archivadas"].clone(), hecho["fallidas"].clone()), (json!(false), json!(2), json!(0)));
    assert!(std::path::Path::new(hecho["empresas"][0]["copia"].as_str().unwrap()).exists());
    assert_eq!(s.ok("ejercicios_listar", json!({})).await["cerrados"][0]["ejercicio"], 2025);
    assert_eq!(s.ok("copias_listar", json!({})).await["total"].as_u64().unwrap(), copias_antes + 2);

    // Repetir: ya estaba archivado. El ejercicio en curso no se archiva si no se pide avanzarlo.
    let otra = s.ok("ejercicios_cerrar_empresas", json!({"ejercicio": 2025, "empresas": ["00001", "00003"], "confirmar": true})).await;
    let estados: Vec<&str> = otra["empresas"].as_array().unwrap().iter().map(|e| e["estado"].as_str().unwrap()).collect();
    assert_eq!(estados, ["ya_archivado", "archivado"]);
    let en_curso = s.ok("ejercicios_cerrar_empresas", json!({"ejercicio": 2026, "empresas": ["00001"], "confirmar": true})).await;
    assert_eq!(en_curso["empresas"][0]["estado"], "no_archivable");
    assert!(en_curso["empresas"][0]["motivo"].as_str().unwrap().contains("ejercicio en curso"));

    // Con avanzar_en_curso, el ejercicio 2026 se archiva y la empresa pasa al 2027.
    let avanzado = s.ok("ejercicios_cerrar_empresas", json!({"ejercicio": 2026, "empresas": ["00002"], "confirmar": true, "avanzar_en_curso": true})).await;
    assert_eq!(avanzado["empresas"][0]["estado"], "archivado");
    let lista = s.ok("empresas_listar", json!({})).await;
    assert_eq!(nombres(&lista), ["ACME", "Beta", "Gamma"]);
    assert_eq!(lista["elementos"][1]["ejercicio"], 2027);
    assert_eq!(lista["elementos"][0]["ejercicio"], 2026);
}

#[tokio::test]
async fn copiar_la_configuracion_a_otras_empresas() {
    let s = comun::sin_empresa().await;
    crear_empresa(&s, "Origen", "12345671F").await;
    crear_empresa(&s, "Destino", "B12345674").await;

    // Origen con ajustes propios.
    s.ok("empresas_abrir", json!({"codigo": "00001"})).await;
    let mut datos = s.ok("empresa_obtener", json!({})).await;
    datos["tipos_iva"] = json!(["21", "10", "4", "0", "5.5"]);
    s.ok("empresa_actualizar", json!({"datos": datos})).await;
    s.ok("formas_pago_crear", json!({"forma": {"nombre": "15/45", "vencimientos": []}})).await;
    // El «Contado» de serie del origen pasa a vencer a 5 días; el del destino seguirá a 0.
    s.ok("formas_pago_actualizar", json!({"id": 1, "forma": {"nombre": "Contado", "vencimientos": [{"unidad": "dias", "cantidad": 5}]}})).await;
    s.ok("listas_guardar", json!({"lista": "familias", "valores": ["Tornillería", "Pinturas"]})).await;
    s.ok("configuracion_actualizar", json!({"configuracion": {"resumir_articulos": true, "texto_copia": "COPIA ORIGEN"}})).await;
    // Destino con una familia propia, que no se debe perder.
    s.ok("empresas_abrir", json!({"codigo": "00002"})).await;
    s.ok("listas_guardar", json!({"lista": "familias", "valores": ["Propia"]})).await;

    let pedido = |confirmar: bool, actualizar: bool| {
        json!({"origen": "00001", "destinos": ["00002"], "confirmar": confirmar, "actualizar_formas_pago": actualizar,
            "elementos": ["tipos_iva", "formas_pago", "familias", "funcionamiento", "textos"]})
    };
    // Simulación: informa y no cambia nada.
    let simulado = s.ok("configuracion_copiar", pedido(false, false)).await;
    assert_eq!((simulado["simulado"].clone(), simulado["empresas"][0]["estado"].clone()), (json!(true), json!("cambiaria")));
    let detalles = simulado["empresas"][0]["cambios"].to_string();
    assert!(detalles.contains("5.5") && detalles.contains("15/45") && detalles.contains("Tornillería"), "{detalles}");
    assert!(!detalles.contains("Contado"), "la forma de pago que ya existe no se toca: {detalles}");
    assert_eq!(s.ok("configuracion_obtener", json!({})).await["resumir_articulos"], false);
    assert_eq!(s.ok("listas_obtener", json!({"lista": "familias"})).await["elementos"], json!(["Propia"]));

    // Aplicada: añade lo que falta, conserva lo propio e iguala las opciones y los textos.
    let hecho = s.ok("configuracion_copiar", pedido(true, false)).await;
    assert_eq!((hecho["aplicadas"].clone(), hecho["empresas"][0]["estado"].clone()), (json!(1), json!("aplicada")));
    assert_eq!(s.ok("empresa_obtener", json!({})).await["tipos_iva"], json!(["21", "10", "4", "0", "5.5"]));
    assert_eq!(s.ok("listas_obtener", json!({"lista": "familias"})).await["elementos"], json!(["Propia", "Tornillería", "Pinturas"]));
    let config = s.ok("configuracion_obtener", json!({})).await;
    assert_eq!((config["resumir_articulos"].clone(), config["texto_copia"].clone()), (json!(true), json!("COPIA ORIGEN")));
    let formas = s.ok("formas_pago_listar", json!({})).await;
    assert!(nombres(&formas).contains(&"15/45".to_string()));
    let contado = formas["elementos"].as_array().unwrap().iter().find(|f| f["nombre"] == "Contado").unwrap();
    assert_eq!(contado["vencimientos"][0]["cantidad"], 0, "el Contado de la empresa de destino sigue igual");

    // Repetir no cambia nada; con actualizar_formas_pago sí cambia el Contado.
    assert_eq!(s.ok("configuracion_copiar", pedido(true, false)).await["empresas"][0]["estado"], "sin_cambios");
    let con_formas = s.ok("configuracion_copiar", pedido(true, true)).await;
    assert!(con_formas["empresas"][0]["cambios"].to_string().contains("Contado"));
    let formas = s.ok("formas_pago_listar", json!({})).await;
    let contado = formas["elementos"].as_array().unwrap().iter().find(|f| f["nombre"] == "Contado").unwrap();
    assert_eq!(contado["vencimientos"][0]["cantidad"], 5);

    // Validaciones.
    let mut mal = pedido(false, false);
    mal["destinos"] = json!(["00001"]);
    assert_eq!(s.error("configuracion_copiar", mal).await["tipo"], "no_permitido");
    let mut sin_elementos = pedido(false, false);
    sin_elementos["elementos"] = json!([]);
    assert_eq!(s.error("configuracion_copiar", sin_elementos).await["tipo"], "no_permitido");
    let mut inexistente = pedido(false, false);
    inexistente["destinos"] = json!(["00009"]);
    assert_eq!(s.error("configuracion_copiar", inexistente).await["tipo"], "no_encontrado");
}

#[tokio::test]
async fn las_herramientas_multiempresa_estan_publicadas() {
    let s = comun::sin_empresa().await;
    let herramientas = s.herramientas().await;
    for h in [
        "copias_todas_hacer",
        "copias_programadas_obtener",
        "copias_programadas_guardar",
        "copias_programadas_ejecutar",
        "empresas_csv_campos",
        "empresas_csv_analizar",
        "empresas_csv_importar",
        "importacion_ejecutar_todas",
        "impuestos_pendientes",
        "ejercicios_cerrar_empresas",
        "configuracion_copiar",
    ] {
        assert!(herramientas.iter().any(|n| n == h), "falta {h}");
    }
}
