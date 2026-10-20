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
