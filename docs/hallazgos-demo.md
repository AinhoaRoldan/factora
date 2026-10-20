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
