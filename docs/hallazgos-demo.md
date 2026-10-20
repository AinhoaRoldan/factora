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
