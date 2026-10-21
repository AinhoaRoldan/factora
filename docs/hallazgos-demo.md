# Hallazgos en la demo (tarea 0.2)

Registro de lo observado en FactuCont 5 al ejecutar `docs/guion-demo.md`.
Herramientas: `tools/dbf_schema.py` (esquema), `tools/dbf_dump.py` (registros).

## 2026-10-20 — Bloque A/B (parcial)

**Estructura en disco**
- `C:\Binarema\FC5\EMPRESA.dbf` — lista de empresas (fichero global).
- Cada empresa tiene su carpeta con nombre = código de empresa (`00001\`).
- En la carpeta de empresa, las plantillas de instalación se copian renombradas:
  `Cliente._bf` → `CLIENTE.dbf`, `._dx` → `.mdx`, `._mt` → `<Documento>.fmt`;
  los `._tf` (RTF) se copian a la carpeta del programa como `Factura.rtf`, etc.
- **Maestros sin sufijo** (`CLIENTE`, `ARTICULO`, `PROVEEDO`, `AGENTE`, `CORRESPO`) y
  **documentos con sufijo numérico** (`INGRESO1`, `ALBARAN1`, `PRESUPU1`, `MOSTRAD1`,
  `GASTOS1`, `PEDIDOS1`, `BIENES1`, `CONTENI1`, `PLAZOS1`).
  Hipótesis: el sufijo es la serie (o el ejercicio). Pendiente: paso 9 del guion.
- `CONTENI1` = líneas de los documentos (contenido), confirmado como tabla aparte por serie.
- `FactuCont.ini` (carpeta del programa) guarda solo disposición de ventanas
  (bandas, anchos de columna, último registro), no parámetros de negocio.

**Datos**
- `EMPRESA.CCC` guarda el IBAN con espacios cada 4 (`ESxx xxxx …`), C29.
- `EMPRESA.BIC` se rellena automáticamente desde `NRBE.dbf`.
- `EMPRESA.TIPORET` = `F` con `RETENCION=21.00` (pendiente: significado de F).
- `CLIENTE.SEPA_TIPO=1` por defecto.
- `CLIENTE.CIUDAD` mezcla código postal y población en un solo campo ("21240, Aroche (Huelva)").
  → Factora: campos separados; el importador debe partir por la primera coma.

**Incidencias**
- La demo se quedó colgada tras guardar un proveedor (15:26). Se cerró con
  `wineserver -k` sin pérdida de datos. Desde ahora el lanzador guarda errores en `re/logs/`.

## 2026-10-20 — Primeros documentos (factura, albarán, presupuesto, tiques, gasto, pedido)

**Numeración**
- `NUMERO` = año con 2 dígitos + correlativo de 5 dígitos: `2600001`. El ejercicio va
  **dentro del número**; no hay campo de ejercicio. El sufijo `1` de los ficheros
  (`INGRESO1`…) sigue sin confirmar (¿serie?): pendiente paso 9 del guion.
- Cada tipo de documento numera por separado (factura, albarán, presupuesto… todos empiezan en 2600001).

**Líneas (`CONTENI1`): una sola tabla para todos los tipos de documento**
- Clave `RFALIN` (C15) = letra de tipo + número alineado a la derecha en 10 + nº de línea en 4:
  `"A" + "   2600001" + "0001"`.
- Letras: `F` factura (ingreso), `A` albarán, `P` presupuesto, `M` mostrador/tique,
  `G` gasto, `D` pedido a proveedor.
- `CODIGO` es texto libre: puede no existir en `ARTICULO` (se facturó "PONER VIGAS" con 0 artículos dados de alta).
- Precisión: `CANTIDAD` 3 decimales, `PRECIO` 5 decimales.
- `COMENTARIO=T` marca líneas de solo texto (sin importe).
- `VALESTOCK` = la línea mueve existencias (F en presupuestos y pedidos).

**Cálculo (verificado con los datos)**
- Base de línea = cantidad × precio × (1 − dto/100): 5 × 2 − 3 % = 9,70; 100 × 0,89 − 5 % = 84,55.
- Las bases se guardan ya agrupadas por tipo de IVA en `BASE1..5`.
- Con la empresa en recargo de equivalencia (`EMPRESA.RE=T`), los **gastos y pedidos** guardan `RE1=5.20`.

**Enlaces**
- Confirmado: el documento **no guarda el código de cliente/proveedor**, solo copia
  `NOMBREF`, `DIRECCIONF`, `CIUDADF`, `CIF`. El importador enlazará por CIF.

**Plazos (`PLAZOS1`)**
- `REFERENCIA` (C11) = letra de tipo + número (`"P   2600001"`).
- Un registro `TIPO=1` con el importe total en negativo ("Importe pre. …") y uno por plazo
  en positivo ("Plazo nº 1 …"). `PENDIENTE` del documento = suma pendiente (2420,00).

**Configuración por empresa: `00001\Empresa.ini`**
- Secciones: `[Funcionamiento]`, `[Formatos de plazos]`, `[Formatos de cabeceras]`, `[Listas]`
  (familias, formas de pago, rutas, conceptos bancarios), `[Tallas y colores]`,
  `[Trazabilidad]`, `[CB de tallas y colores]`, `[Firmas]` (`PDF clave`, `VF impuesto`).
- Formas de pago por defecto: Contado, 30, 60, 90 días, 30/60, 30/60/90, 4, 5, 6 meses.
- `Impedir tiques 3000=Sí`, `Ajustar tiques=Sí`, `Sufijo en recibos=000`, `Días aviso alb=7`.

**Wine**
- Las subventanas no aparecían hasta pulsar el icono en la barra de tareas.
  Aplicado `UseTakeFocus=N` en el registro del prefijo (pendiente de confirmar que lo arregla).

## 2026-10-20 — Paso 9: segunda serie (manejado en Xvfb con Wine 9.0)

**Entorno**
- Con Wine 11 (sistema) las subventanas y desplegables se mostraban tarde o nunca, también
  en Xvfb sin gestor de ventanas: no era culpa de Cinnamon/Muffin.
- Con **Wine 9.0 portable** (Kron4ek) todo responde al instante. Nuevo prefijo win32
  `~/.wine-factucont9` (copia de `C:\Binarema` + claves de registro Borland/Binarema).
  **Este prefijo es ahora el de referencia**; el antiguo (`~/.wine-factucont`) queda sin uso.
- Control automático con `tools/xctl.py` sobre `DISPLAY=:99`.

**Series — RESUELTO**
- La serie va **dentro de `NUMERO`** (C10): 3 caracteres de serie alineados a la izquierda
  + 7 de número alineado a la derecha. Serie general = 3 espacios.
  `"   2600001"` (general), `"B  2600001"` (serie B).
- Todas las series comparten fichero (`INGRESO1.dbf`). **El sufijo `1` de los ficheros no es la serie**
  (sigue pendiente: ¿ejercicio? ¿versión?).
- Líneas: `RFALIN` = tipo + NUMERO completo + línea → `"FB  2600001" + "0001"`.
- Cada serie numera por separado: la primera factura de B propuso `2600001`.
- Crear serie: desplegable Serie → "nueva serie…" → diálogo de hasta 3 letras/números.
  El diálogo indica **"R = Serie rectificativa"** (la letra R está reservada para rectificativas).
- Una serie recién creada aparece vacía y solo persiste al grabar un documento en ella (confirmado).

**Veri*factu — al grabar la factura**
- La factura se graba en local y a continuación FactuCont intenta registrarla en Veri*factu.
- Sin certificado: diálogo de error "NO SE HA EFECTUADO EL REGISTRO EN VERI*FACTU — es necesario
  activar un CERTIFICADO DE USUARIO válido (Otros | Configurar FactuCont… | Certificado de Usuario)".
  → El envío lo hace el propio programa con el certificado del usuario (no un servicio intermedio).
- Sin registro, `VF_ESTADO` queda vacío y `RECTIFICA` vacío.
- La factura queda grabada aunque falle el registro (habrá que ver cómo reintenta).

**Cálculo**: 2 × 50,00 a 21 % → base 100,00, IVA 21,00, total 121,00 (correcto, sin sorpresas).

## 2026-10-20 — Paso 7: cálculo de totales con 3 tipos de IVA y descuentos

Factura `2600002` (serie general). Datos de entrada y resultado de FactuCont:

| Línea | Cant. | Precio | Dto. | IVA | Importe exacto | Redondeado |
|---|---|---|---|---|---|---|
| A | 1 | 0,005 | 0 | 21 | 0,005 | 0,01 |
| B | 1 | 0,005 | 0 | 21 | 0,005 | 0,01 |
| C | 3 | 10,333 | 7,5 | 21 | 28,674075 | 28,67 |
| D | 1,5 | 19,99 | 0 | 10 | 29,985 | 29,99 |
| E | 7 | 0,155 | 3 | 4 | 1,05245 | 1,05 |

Sin descuento general: bases 28,69 / 29,99 / 1,05; IVA 6,02 / 3,00 / 0,04; total 68,79.
Con descuento general 5 %: bases **27,26 / 28,49 / 1,00**; IVA **5,72 / 2,85 / 0,04**; total **65,36**.

**Reglas confirmadas**
1. Importe de línea = cantidad × precio × (1 − dto/100), **redondeado a 2 decimales por línea**,
   mitad hacia arriba (0,005 → 0,01). Agrupar sin redondear daría 28,68 en vez de 28,69.
2. El redondeo es decimal exacto: 1,5 × 19,99 = 29,985 → 29,99 (en coma flotante saldría 29,98).
3. Base del grupo de IVA = suma de importes de línea ya redondeados.
4. Descuento general: se aplica a la **base de cada grupo ya redondeada** y se vuelve a redondear
   (28,69 × 0,95 = 27,2555 → 27,26). Sobre importes sin redondear daría 27,25.
5. Cuota de IVA = base del grupo (ya con descuento general) × tipo, redondeada a 2 decimales.
6. Total = Σ (base + cuota IVA + cuota RE) − retención.
7. Se almacena: `BASEn` **neto de descuento general**, `IVAn` tipo, `DESCUENTO` (%) en cabecera.
   En `CONTENI` solo cantidad, precio, dto e IVA de cada línea; el importe de línea no se guarda.
8. La rejilla admite precio con 3+ decimales y descuento con decimales (7,5 %).

**Pendiente**: orden respecto a la retención (paso con cliente que retiene) y RE (cliente con recargo).
Este caso se usará como test de referencia del motor de cálculo de Factora (tarea 2.1).

## 2026-10-20 — Retención, recargo de equivalencia, exento e IVA incluido (pasos 7 y 8)

Mismas 5 líneas y dto. general 5 % del paso 7, cambiando solo la casilla del documento.

| Factura | Casilla | Resultado | Total |
|---|---|---|---|
| 2600003 | Retiene (21 % por defecto de la empresa, editable por documento) | Retenido 11,92 | 53,44 |
| 2600004 | Acogido al RE | RE 1,42 / 0,40 / 0,01 | 67,19 |
| 2600005 | IVA incluido | Bases 22,53 / 25,90 / 0,96; IVA 4,73 / 2,59 / 0,04 | 56,75 |
| 2600006 | IVA incluido, 1 línea de 10,00 € al 21 % | Base 8,26; IVA 1,73 | **9,99** |
| (no guardada) | Exento de IVA | Todas las líneas a 0 %; una sola base de 59,73 | 59,73 |

**Reglas confirmadas**
1. **Retención** = Σ bases (ya con descuento general) × % retención, redondeada:
   (27,26 + 28,49 + 1,00) × 21 % = 11,9175 → 11,92. Se resta del total.
   Se guarda `RETENCION` (%) y `RETENIDO` (importe).
2. **Recargo de equivalencia**: por grupo, base × % RE redondeado (0,005 → 0,01, mitad arriba).
   Tipos que aplica: 21 → 5,2; 10 → 1,4; 4 → 0,5. Se guardan en `RE1..5` (el %, no el importe).
3. **IVA incluido**: marcar la casilla **no convierte los precios**, los reinterpreta como IVA incluido.
   Por grupo: importe bruto = Σ líneas redondeadas → descuento general → redondeo →
   base = bruto / (1 + IVA) redondeada → **cuota = base × IVA redondeada** (no bruto − base).
   `BASEn` se guarda **sin IVA** y `IVAINCL=T`.
4. ⚠️ Consecuencia de 3: un precio de 10,00 € con IVA incluido factura **9,99 €** (8,26 + 1,73).
   FactuCont no ajusta el céntimo en facturas (la opción "Ajustar tiques" solo afecta a tiques).
   **Factora**: en documentos con IVA incluido, cuota = bruto − base, para que el total coincida
   con el precio mostrado. Documentarlo como diferencia intencionada.
5. **Exento de IVA**: pone el IVA de todas las líneas a 0 % y agrupa en una sola base.
6. La lista de Ingresos muestra en **rosa** las facturas 2600001 y 2600002 (hipótesis: sin registrar
   en Veri*factu; pendiente de confirmar).

**Automatización**: `tools/demo_factura.sh [g|r|x|v]` crea la factura de referencia en la demo.
Las casillas se marcan con Alt+letra (Aco**g**ido, **R**etiene, E**x**ento, I**V**A incluido);
si Alt solo enfoca, Espacio la marca.

## 2026-10-20 — Paso 10: plazos y cobros

Factura `2600007`: 1 × 100,00 al 21 % = 121,00; fecha 20/10/2026, fecha de operación 01/10/2026,
forma de pago "30/60/90 días"; se marca pagado el plazo 1.

**Almacenamiento (`PLAZOS1`) — RESUELTO**
- La marca de pagado es el campo **`TIPO`**: `1` = fila de cargo (importe total en negativo,
  "Importe fra. N"), `X` = plazo pagado, vacío = plazo pendiente.
- `REFERENCIA` = letra de tipo + NUMERO (serie incluida): `"F   2600007"`.
- Cabecera: `PENDIENTE` = Σ plazos pendientes (80,67) y `FORMAPAGO` como texto ("30/60/90 días").
- No hay campo de pagado en la cabecera: *Pagado* ⇔ `PENDIENTE = 0`.

**Generación de plazos**
1. Al elegir la forma de pago (al salir del campo) se regeneran los plazos.
2. Vencimientos desde **`FECHA`** (fecha de factura), no desde `FECHAOPERA`.
3. "30 días" = **+1 mes natural** (20/10 → 20/11 → 20/12 → 20/01), no +30 días.
4. Reparto: cada plazo = resto pendiente / plazos restantes, redondeado:
   121/3 = 40,333 → 40,33; 80,67/2 = 40,335 → **40,34**; resto 40,33.
   El céntimo sobrante cae en un plazo intermedio, no en el último.
5. Concepto: "Plazo nº {n} fra. {numero}" / cargo: "Importe fra. {numero}".

**Recalcular con plazos pagados**
6. Los plazos marcados como pagados **se conservan** (aviso: "Hay plazos que no se eliminarán
   para recalcular los vencimientos porque usted los marcó personalmente o porque se
   corresponden con recibos ya realizados").
7. El pendiente se reparte en **una tabla de plazos completa nueva** (30/60/90 → 3 plazos de
   26,89), sin descontar el plazo ya pagado. La numeración se repite ("Plazo nº 1" aparece dos veces).
   → Corrige la regla 7 de `03-documentos-de-venta.md`.
8. Cambiar el titular de una factura existente pregunta "¿Desea conservar, en lo posible, los datos
   actuales de facturación de …?"; con "No" se cargan las condiciones del cliente nuevo
   (incluida su forma de pago, que regenera los plazos pendientes).

**Otros**
- *IVA incluido* se propone con el valor del último documento (confirmada regla 12).
- FactuCont permite modificar una factura ya grabada sin restricciones (no registrada en Veri*factu).
- Fechas: se teclean como "d/m/aaaa", "d/m" o "d"; `H` = hoy; ↑↓ cambia día, Ctrl+↑↓ cambia mes.

**Factora**: reparto determinista con el sobrante en el último plazo, numeración continua al
recalcular y vencimientos configurables (meses naturales o días).

## 2026-10-20 — Paso 11: facturar albaranes y existencias

Artículo `ART1` (existencias 100, compra 5, venta 10). Albarán `2600002` con 10 × ART1.

| Acción | Existencias ART1 | Albaranes |
|---|---|---|
| Alta del artículo | 100 | — |
| Grabar albarán 2600002 (10 uds.) | **90** | FACTURADO=F |
| Facturar albaranes 2600001 + 2600002 → factura 2600008 | **90** (no descuenta otra vez) | ambos FACTURADO=T |
| Borrar la factura 2600008 | **100** (devuelve las 10 uds.) | siguen FACTURADO=T ⚠️ |
| Desmarcar *Facturado* en albarán 2600002 | **90** | 2600002 FACTURADO=F |

**Reglas confirmadas**
1. El albarán mueve existencias al grabarse; no pasa por Veri*factu.
2. *Operaciones → Facturar albaranes*: filtro (serie, cliente, fechas, solo pagados) → Buscar →
   Añadir / Marcar todos → Aceptar. Varios albaranes del mismo cliente generan **una factura**.
3. Con "Usar cabeceras como separadores" (activo por defecto) se inserta antes de cada albarán una
   línea de comentario `===== albarán nº {numero} de {fecha} =====` (`COMENTARIO=T`, `VALESTOCK=F`).
4. Las líneas copiadas llevan `VALESTOCK=T` pero **no vuelven a descontar** existencias al facturar.
5. Borrar una factura: el registro queda **marcado como borrado** en el DBF (borrado lógico dBase),
   **devuelve existencias** de sus líneas y **no** desmarca los albaranes de origen → estado
   incoherente hasta que el usuario desmarca *Facturado* a mano (que vuelve a descontar).
   El albarán 2600001 queda FACTURADO=T sin factura (huérfano).
6. Al borrar, el editor se abre en solo lectura con un botón **Borrar** (Espacio/Intro confirma).
7. En el artículo, `IVA` guarda la **posición** del tipo en la tabla de la empresa (21 % → `4`), no el %.
8. Al teclear un código de artículo existente en una línea se rellenan descripción y precio y el
   cursor **salta a una línea nueva** (cantidad 1 por defecto).
9. Lista de albaranes: columna **S/F** con punto verde = sin facturar.

**Factora**: la factura guarda la relación con sus albaranes de origen; una factura emitida no se
borra (rectificativa), y anular el vínculo albarán-factura es una operación explícita y coherente
con el almacén. El importador debe leer registros con borrado lógico (`*`) y descartarlos.

## 2026-10-20 — Importador (módulo I): prueba con la carpeta de la demo

Copia de `~/.wine-factucont9/drive_c/Binarema/FC5` (sin modificarla) importada con `importacion_ejecutar`
y con el asistente de la interfaz. Resultado:

- **Análisis**: 1 empresa (00001, sin clave); `INGRESO1` 8 vigentes + 1 borrada, `CONTENI1` 32 + 4 borradas,
  `PLAZOS1` 7, `MOSTRAD1` 3, `ALBARAN1` 2, `PRESUPU1`, `GASTOS1`, `PEDIDOS1` 1, maestros 1 cliente,
  1 proveedor, 1 artículo, 0 agentes.
- **Importado todo**: 8 facturas (incluida la de serie B), 2 albaranes, 1 presupuesto, 3 tiques, 1 gasto,
  1 pedido; 0 omitidos; **0 descuadres** de bases ni de retención (también en las facturas con descuento
  general, RE, retención e IVA incluido). Totales iguales a los de FactuCont salvo la factura con IVA incluido
  de 10,00 € (FactuCont 9,99; Factora 10,00: diferencia intencionada de cálculo, las bases coinciden).
- Factura 2600007: plazo 1 cobrado y 3 pendientes de 26,89 → pendiente 80,67 como en FactuCont.
- Artículo ART1: IVA en posición `4` → 21 %; existencias 90 (iniciales ajustadas a 100 porque el albarán
  2600002 resta 10 al importarse).
- 1 aviso: el albarán 2600001 figura como facturado pero su factura (2600008) está borrada: queda pendiente de
  facturar (el estado incoherente de FactuCont descrito en el paso 11).
- La tabla de impuestos está en `FactuCont.ini` (global), `[General] IVA y RE=(IVA,RE,"0","0","4","0,5","5",
  "0,62","10","1,4","21","5,2")`: nombres y luego pares IVA/RE; la posición del artículo es el índice del par
  (base 0).

**Hipótesis aplicadas (sin confirmar en la demo)**: `EPIGRAFE` de gastos y proveedores es la posición base 0
(0–9); `DEDUCIBLE` 0 = sí, 1 = no, 2 = solo IVA (se importa como deducible); `EURO = F` = pesetas (÷ 166,386);
los ficheros con otro sufijo (`INGRESO2`…) son otro juego de documentos con su `CONTENI2`/`PLAZOS2`.

## 2026-10-21 — Tallas y colores y trazabilidad en los ficheros (prefijo de Wine copiado, Xvfb)

Copia del prefijo `~/.wine-factucont9` en una carpeta temporal (sin tocar el original). Se activaron las opciones en
*Otros → Configurar FactuCont… → Empresa activa → Tallas y Col / Trazabilidad* y se grabaron un artículo y una
factura con talla y color y, en otra copia, con lote.

**Activación**
- Al activar tallas o colores FactuCont reestructura `CONTENI1` (lo deja como `conteni1.DBF`) y crea `TALLASYC.dbf`
  a partir de las plantillas `Tallasyc._bf`/`._dx`. Con trazabilidad, igual con `TRAZABIL.dbf`.
- Trazabilidad y tallas/colores son incompatibles: con ambas en `Empresa.ini`, FactuCont avisa y se cierra.
- Editar `Empresa.ini` a mano no basta: sin las tablas, al grabar falla con «Table does not exist» o
  «Field 'CTC' not found». Tras activarlas desde la configuración y cerrar el programa a la fuerza, `Empresa.ini`
  seguía diciendo `No`: el importador da por activas las opciones que usan las tablas.

**Tallas y colores**
- `TALLASYC` (`CTC` C25, `STOCK` F11,3, `STOCKMIN` F11,3), índice por `CTC`. Una fila por combinación en uso,
  incluidas las genéricas: `CTC` = código del artículo (14) + talla (4, `####` = genérica) + color (7, `#######` =
  genérico). El color son los 7 primeros caracteres de su entrada de `Colores=` (patrón + BGR: `0000000` negro,
  `00000FF` rojo).
- Al activar, las existencias del artículo pasan a la combinación genérica/genérica; `ARTICULO.STOCK` y `STOCKMIN`
  son la suma de las combinaciones.
- `CONTENI` gana `CTC` C25 con el mismo formato; las líneas anteriores quedan con su código + `###########`.
- `Empresa.ini`: `[Tallas y colores] Usar tallas/Usar colores/Tallas=(…)/Colores=(…)` y
  `[CB de tallas y colores] Nombre n/Patrón n/Tallas FC n/Tallas CB n/Colores FC n/Colores CB n` (las tallas van
  rellenas a 4 con espacios y la genérica es `####`).

**Trazabilidad**
- `TRAZABIL` (`CODIGO` C14, `LOTE` C10, `CADUCIDAD` D, `STOCK` F11,3), índices por `CODIGO` y `CADUCIDAD`.
- Al habilitarla se crea en cada artículo el lote `AA-0000` con caducidad 01/01/1000 (= sin caducidad) y sus
  existencias; los lotes nuevos se proponen `AA-0001`… (editables).
- `CONTENI` gana `LOTE` C10 y `CADUCIDAD` D; todas las líneas anteriores, también las que no son de artículos,
  quedan con `AA-0000` y 01/01/1000. La línea de venta elige el lote de un desplegable («AL-77 (31/12/2027)»).

**Importador**: lo lee todo así (`crates/factora-import/src/variantes.rs`); las existencias de partida de cada
combinación y de cada lote se calculan para que las actuales coincidan con las de FactuCont. El lote de las líneas
de artículos sin trazabilidad (o que no son artículos) se descarta.

