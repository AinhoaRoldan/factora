# Guion de pruebas en la demo (tarea 0.2)

Objetivo: resolver las dudas de `docs/spec/` que solo se aclaran usando FactuCont.
Usar **solo datos inventados**. La demo admite 25 registros por fichero.
Arranque: `tools/factucont.sh`.

Después de cada bloque, avisar para que se haga un volcado de los `.dbf` generados
(`tools/dbf_schema.py` + volcado de registros) y anotar respuestas en la spec.

## Bloque A — Estructura de datos (prioridad máxima)
1. Crear la empresa "Pruebas Factora SL" con CIF inventado y clave vacía.
   → ¿Dónde crea sus ficheros? ¿Una carpeta por empresa? ¿Por ejercicio?
2. Configurar FactuCont: anotar todas las pestañas y valores por defecto (capturas).
   → ¿Se guarda por empresa, en INI o en el registro?
3. Crear 3 tipos de IVA (21, 10, 4), recargo de equivalencia activado.

## Bloque B — Maestros
4. Dos clientes: uno normal y otro con recargo de equivalencia y retención IRPF.
   Uno de ellos con el mismo nombre fiscal que otro cliente (para ver el enlace por nombre).
5. Tres artículos: uno por cada tipo de IVA, uno con precio calculado por margen
   (precio de compra sin decimales).
6. Un agente con comisión.

## Bloque C — Facturación y cálculo (el más importante)
7. ✅ (ver hallazgos) Factura en serie normal con 3 líneas de tipos de IVA distintos, descuento por línea
   y descuento general. → bases, redondeos, orden descuento/retención.
8. ✅ (ver hallazgos) Misma factura con "IVA incluido". Pendiente: IVA incluido + RE a la vez.
9. ~~Factura en una **segunda serie**~~ ✅ prefijo de 3 caracteres dentro de NUMERO (ver hallazgos).
10. ✅ (ver hallazgos) Factura con forma de pago a 3 plazos. Marcar un plazo como pagado.
    → ¿cómo guarda el estado del plazo?
11. ✅ (ver hallazgos) Albarán → facturarlo. Luego desmarcar "Facturado" con la factura existente y tras borrarla.
    → existencias en cada caso.
12. Presupuesto → facturarlo.
13. Venta en mostrador con IVA incluido de 3 líneas → facturar ventas en mostrador.
    → ajuste de céntimos y posible doble cómputo.
14. Abono (rectificativa) de la factura del paso 7.
    → ¿qué tipo de rectificativa? ¿campo RECTIFICA?

## Bloque D — Veri*factu
15. Revisar en Configurar las opciones de certificado y Veri*factu (sin certificado real).
16. Intentar editar y borrar la factura del paso 7 después de emitirla.
    → ¿lo impide? ¿qué pasa con VF_ESTADO?
17. Abrir Estadística → Consultar Veri*factu y anotar qué pide y qué muestra.
18. Imprimir la factura a PDF → ¿aparece el QR? ¿qué contiene?

## Bloque E — Gastos y fiscal
19. Dos facturas de gasto (una con retención) y un bien de inversión.
20. Generar el modelo 303 y el 130 del trimestre → capturas de las casillas.
21. Pedido a proveedor → facturarlo. → ¿da entrada en almacén?

## Bloque F — Impresión
22. Editor de formatos: abrir el formato de factura y capturar la lista completa del
    diálogo "Campo de datos" (todas las variables disponibles).

## Resultado esperado
- Volcado de esquemas y registros de todas las tablas nuevas → `re/esquema_tablas.txt`.
- Respuestas anotadas en cada spec (sustituir la duda por la regla confirmada).
- Capturas en `re/capturas/` (fuera de git).
