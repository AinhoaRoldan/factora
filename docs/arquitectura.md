# Arquitectura de Factora y receta para añadir un módulo

## Capas (SOLID)

```
crates/factora-core   Dominio puro: entidades, validación y reglas. Sin E/S, sin reloj, sin BD.
crates/factora-app    Casos de uso (Servicio*) + puertos (traits Repositorio*, Reloj, AlmacenEmpresas).
crates/factora-db     Adaptador SQLite: implementa los puertos sobre `BaseDatos` (una BD por empresa).
crates/factora-mcp    Adaptador MCP: una herramienta por caso de uso, sin lógica.
app/src-tauri         Adaptador de escritorio: un comando Tauri por caso de uso, sin lógica.
app/src               Interfaz Svelte 5: solo presenta; nunca valida ni calcula reglas de negocio.
```

- **S**: cada servicio y cada fichero, una responsabilidad (`clientes.rs`, `documentos.rs`…).
- **O**: tablas o políticas variables detrás de traits (p. ej. `TablaRecargo`); los módulos se
  añaden sin tocar los existentes salvo en los puntos de registro listados abajo.
- **L/I**: puertos pequeños por módulo (`RepositorioClientes`, `RepositorioDocumentos`…).
- **D**: los servicios reciben `Arc<dyn Puerto>`; `Aplicacion::con_reloj` compone todo.

## Convenciones

- Nombres y comentarios en español; comentarios escasos, que expliquen el porqué.
- Dinero y porcentajes: `rust_decimal::Decimal`, nunca `f64`. Redondeo con `dinero::redondear`
  (céntimos, mitad alejándose de cero, siempre 2 decimales). En SQLite como TEXT; en JSON como texto.
- Fechas: `chrono::NaiveDate`; "hoy" solo a través del puerto `Reloj`.
- Errores de casos de uso: `ErrorApp` (validacion, no_encontrado, duplicado, sin_empresa,
  no_permitido, almacenamiento). Validación de entidades en core con `validacion::Validador`
  (todos los errores por campo a la vez).
- Tipos expuestos por MCP llevan `#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]`.
- Diferencias deliberadas con FactuCont: documentarlas en el código como **diferencia intencionada**.
- Reglas de otro módulo sobre los documentos (ejercicio archivado, límite de tiques…): implementar
  `ReglaDocumentos` en el módulo y registrarla con `ServicioDocumentos::con_regla` en
  `Aplicacion::con_reloj`, sin tocar la lógica de documentos.
- Interfaz: aspecto de aplicación de escritorio. Nada de controles HTML nativos (`<select>`,
  casillas nativas, `<input type=date>`…): usar/crear componentes en `app/src/lib/componentes`
  (`Selector`, `Casilla`, `Campo`…). Texto no seleccionable salvo en campos. Atajos de FactuCont.
  Sin dependencias de red (fuentes, iconos, CDN).
- Ficheros (maestros): `componentes/Fichero.svelte` (lista, búsqueda, Ins/Intro/Supr, confirmación,
  barra de atajos) + editor sobre `PanelEditor.svelte`; importes y porcentajes con
  `CampoDecimal.svelte` (formato «1.234,56»); diálogos con `Dialogo.svelte`, menús con `MenuAcciones.svelte`;
  errores por campo con `lib/formulario.ts`.

## Receta: añadir un módulo (p. ej. «artículos»)

1. **core** `src/articulo.rs`: tipos (`DatosArticulo`, `Articulo`…), `validar()`, reglas puras y
   sus tests. Registrar `pub mod` en `lib.rs`.
2. **app** `src/articulos.rs`: puerto `RepositorioArticulos` + `ServicioArticulos` con tests contra
   `pruebas::RepositoriosEnMemoria` (añadir allí la implementación en memoria). Registrar:
   - `lib.rs`: `mod`, `pub use`, añadir el puerto al supertrait `Repositorios` (y su `impl`),
     campo en `Aplicacion` y construcción en `Aplicacion::con_reloj`.
3. **db** `migraciones/NNNN_<modulo>.sql` (añadir al final de `MIGRACIONES`; nunca editar una
   migración ya publicada) + `src/<modulo>.rs` con `impl RepositorioX for BaseDatos` y tests
   en memoria (`BaseDatos::en_memoria()`).
4. **mcp** `src/herramientas/<modulo>.rs` con `#[tool_router(router = r_<modulo>, vis = "pub(crate)")]`;
   registrar en `herramientas/mod.rs` y sumar `Self::r_<modulo>()` en `ServidorFactora::new`.
   Prueba de extremo a extremo en `tests/<modulo>.rs` usando `tests/comun` (`con_empresa()`,
   `s.ok(...)`, `s.error(...)`). Toda funcionalidad debe poder probarse por MCP.
5. **escritorio** `app/src-tauri/src/comandos/<modulo>.rs` (comandos finos sobre
   `estado.app()?`), registrar en `comandos/mod.rs` y en `generate_handler!` de `lib.rs`.
6. **interfaz** `app/src/lib/<modulo>/`, tipos en `lib/tipos.ts`, llamadas en `lib/api.ts`
   (único sitio con nombres de comandos), entrada en la barra lateral.
7. **Comprobar**: `cargo test --workspace`, `cargo clippy --workspace --all-targets` sin avisos,
   `cd app && npm run build` sin errores ni avisos, y capturas en Xvfb de las pantallas nuevas.
8. Actualizar `docs/funcionalidades.md` (estado de cada función).

## Ejecutar y depurar

- MCP: `cargo run -q -p factora-mcp -- [--datos DIR] [--empresa 00001]` (registrado en `.mcp.json`).
- Escritorio: `cd app && npx tauri dev` (o `npx tauri build --debug --no-bundle`).
  `FACTORA_DATOS=DIR` cambia el directorio de empresas (el mismo para MCP y escritorio).
- Pantalla virtual para capturas: `Xvfb :98 -screen 0 1400x860x24`, luego
  `DISPLAY=:98 WEBKIT_DISABLE_COMPOSITING_MODE=1 target/debug/factora-desktop` y
  `.tools/venv/bin/python -I tools/xctl.py {key|type|click|shot|wins}` con `DISPLAY=:98`.

## Importación desde FactuCont

`crates/factora-import` (adaptador) implementa el puerto `LectorFactuCont`: lector dBase propio (`dbf.rs`,
Windows-1252, borrado lógico), INI (`ini.rs`) y traducción pura de registros a datos de Factora
(`traduccion.rs`). `ServicioImportacion` (factora-app) crea la empresa nueva con `GestorEmpresas`, da de alta los
maestros con sus casos de uso y guarda los documentos con `ServicioDocumentos::importar`. **Decisión**: los
documentos importados son históricos: entran emitidos con su número original, sin registros Veri*factu nuevos y
sin pasar las reglas de documentos (límite de tiques, ejercicio cerrado); las bases de FactuCont se comparan con
el cálculo de Factora y las diferencias se informan, no se corrigen. `factora_import::muestra` crea una carpeta
sintética para pruebas (los datos reales no van al repositorio).
