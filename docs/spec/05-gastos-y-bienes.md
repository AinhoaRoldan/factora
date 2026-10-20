# 05 — Gastos, pedidos a proveedores y bienes de inversión

> Especificación funcional de sala limpia. Fuente: ayuda de FactuCont 5 ("El menú Ficheros":
> Gastos, Pedidos, Bienes de inversión; referencias a Contabilidad y Configuración) y
> `re/esquema_tablas.txt`. Redacción propia. Reglas comunes (series, numeración, líneas,
> cálculo de totales, plazos, cambio de titular) en `03-documentos-de-venta.md`.

Índice:
1. Gastos (facturas recibidas)
2. Pedidos a proveedores
3. Bienes de inversión

---

## 1. Gastos (facturas recibidas)

**Propósito.** Registrar todas las facturas recibidas: compras de mercancía (con contenido, dan
entrada al almacén) y cualquier otro gasto (sin contenido: alquiler, suministros, nóminas…).
Alimenta el libro de gastos/recibidas y los modelos 303, 130, 111, 115, 180, 190 y 347.

**Datos** (`Gastos._bf`)

| campo | tipo | descripción | origen DBF |
|---|---|---|---|
| numero | texto(10) | Número interno de registro (propio de la empresa) | `NUMERO` |
| fecha | fecha | Fecha de la factura / registro | `FECHA` |
| fecha_operacion | fecha | Fecha de operación si distinta | `FECHAOPERA` |
| proveedor_nombre_fiscal | texto(40) | Snapshot del proveedor | `NOMBREF` |
| proveedor_nif | texto(20) | | `CIF` |
| base1..5 / iva1..5 / re1..5 | decimal | Desglose por tipo | `BASEn/IVAn/REn` |
| exento | bool | Proveedor factura sin IVA (p. ej. compras en el extranjero) | `EXENTO` |
| iva_incluido | bool | | `IVAINCL` |
| descuento | decimal(6,2) % | Descuento general | `DESCUENTO` |
| retencion | decimal(5,2) % | % de retención que practica la empresa al proveedor | `RETENCION` |
| retenido | decimal(14,2) | Importe retenido | `RETENIDO` |
| pendiente | decimal(14,2) | Pendiente de pago | `PENDIENTE` |
| sin_contenido | bool | Factura sin líneas: se teclean bases directamente | `SINCONT` |
| epigrafe | entero 1..10 | Clasificación del gasto (posición, no texto) | `EPIGRAFE` N1 |
| deducible | enum | Sí / No / Sólo el IVA | `DEDUCIBLE` N1 |
| num_factura_proveedor | texto(10) | Nº de la factura del proveedor | `NUMFACTURA` |
| forma_pago, dias_pago | texto | Aplazamiento y días de pago | `FORMAPAGO`, `DIASPAGO` |
| moneda_euro | bool | | `EURO` |
| líneas | — | Solo con contenido; ver 03 §1 | `Conteni` |

**Reglas de negocio**

1. Editor equivalente al de Ingresos (pestañas *Datos generales* y *Datos comerciales*), pero sin
   *Imprimir*, *Configurar* ni *Copias*: las facturas de gastos no se imprimen.
2. **Con contenido**: los artículos del fichero suben existencias. Artículos inexistentes no se
   crean y no mueven stock.
3. Los precios de la factura **no** cambian el precio de compra del artículo, salvo que la empresa
   active "modificar el precio de compra al editar gastos o pedidos"; en ese caso solo cambian el
   precio de compra y los precios de venta calculados por margen.
4. **Sin contenido** (casilla *Factura de gasto sin contenido*): desaparece la rejilla y se
   introducen directamente bases, IVA, RE y retención. La ayuda habla de **hasta tres** bases; el
   DBF tiene cinco.
5. **Número interno**: autonumerado (03 §0 regla 12) y modificable. Como las facturas recibidas
   llegan desordenadas, Contabilidad → *Reordenar gastos* renumera por orden cronológico:
   a. Opera dentro de **una serie** (repetir por serie).
   b. Ordena por fecha y asigna números correlativos desde un número inicial dado por el usuario.
   c. No modifica `NUMFACTURA`.
   d. Error "solapamiento en el gasto nº X" si un número a asignar ya lo tiene un gasto fuera del
      rango (p. ej. con fecha de otro ejercicio).
   e. Error "número inicial demasiado pequeño" si el número inicial no tiene longitud suficiente
      (no se amplía la longitud).
   f. Se recomienda copia de seguridad previa.
6. **Epígrafe**: 10 posiciones; textos por omisión: 1 Sueldos y salarios, 2 Seguridad Social,
   3 Compras y servicios, 4 Suministros, 5 Alquileres, 6 Gastos financieros y seguros,
   7 Tributos no estatales, 8 Reparaciones y conservación, 9 Trabajos de otras empresas, 10 Otros.
   Renombrables por empresa; como se guarda la posición, renombrar reclasifica los existentes.
7. El epígrafe se propone desde la ficha del proveedor ("epígrafe de gasto más frecuente",
   `Proveedo.EPIGRAFE`); también retención (`Proveedo.RETENCION`), exento ("factura sin IVA"),
   forma y días de pago.
8. Clasificación para modelos de retenciones según el **texto** del epígrafe:
   - Contiene "Nómina", "Sueldo" o "Salario" → rendimientos del trabajo (111/190).
   - Contiene "Alquiler" o "Arrendamiento" → arrendamientos (115/180).
   - Se reconocen también sus equivalentes en catalán, gallego y euskera.
   - Resto con retención → (por deducción) actividades profesionales en 111/190 (a confirmar).
9. **Deducible**:
   - *Sí*: computan base (gasto deducible en 130) e IVA (soportado deducible en 303).
   - *No*: no computa nada.
   - *Sólo el IVA*: deduce el IVA pero no la base (caso típico: compra de inmovilizado, cuya
     base se deduce vía amortización en *Bienes de inversión*).
10. Cambio de proveedor en un gasto existente: misma pregunta conservar/recalcular (03 §0 r. 13).
11. Moneda: pesetas solo para fechas anteriores a 2002.
12. Totales, RE, retención, descuentos y plazos según 03 §2 y §3.
13. Libro de gastos: lista por epígrafe y muestra el número de factura del proveedor.

**Flujos**
- Compra de mercancía: Insertar → proveedor → líneas → nº fra. proveedor → epígrafe/deducible →
  Datos comerciales (forma de pago) → Aceptar.
- Gasto general: Insertar → proveedor → marcar *sin contenido* → bases/IVA/retención → epígrafe →
  Aceptar.
- Fin de periodo: Reordenar gastos por serie.

**Atajos y comportamiento de UI**
- Menú emergente / barra: Listado (de documentos), Estadística (cálculo del beneficio).
- Columnas extra de talla/color/lote en facturas con contenido si la empresa las usa.

**Mejoras para Factora**
- Separar **número de registro** interno (correlativo por ejercicio, asignado por fecha de
  registro, sin necesidad de "reordenar") y **número de factura del proveedor** (más largo que 10
  caracteres; obligatorio). Fecha de expedición y fecha de registro/contabilización distintas.
- Detección de duplicados (mismo NIF + número de factura del proveedor).
- Base sin contenido con 5 tipos (o ilimitados), no 3.
- Clasificación de retenciones por **clave de percepción** explícita (A, G, …) y tipo de renta
  (trabajo, profesional, arrendamiento) en vez de buscar palabras en el epígrafe.
- Prorrata y deducibilidad parcial (%) además de Sí/No/Sólo IVA; inversión del sujeto pasivo,
  adquisiciones intracomunitarias e importaciones (DUA) para el 303.
- Adjuntar el PDF/imagen de la factura recibida; importación de Facturae/UBL recibidas.
- Libro registro de facturas recibidas en formato AEAT.

**Dudas abiertas**
- ¿Tres o cinco bases en gastos sin contenido? (UI vs DBF).
- Codificación de `EPIGRAFE` N1 (¿0–9 o 1–9 con 0 = 10?) y de `DEDUCIBLE` N1.
- ¿Las retenciones de epígrafes que no son trabajo ni alquiler van al 111 como profesionales?
- ¿Se puede cambiar `SINCONT` en una factura ya grabada con líneas?

---

## 2. Pedidos a proveedores

**Propósito.** Documentos de compra enviados a proveedores. Sin efecto contable; pueden dar
entrada de stock al recibirse y se convierten en factura de gastos.

**Datos** (`Pedidos._bf`): como Gastos, más:

| campo | tipo | descripción | origen DBF |
|---|---|---|---|
| recibido | bool | Mercancía recibida: da entrada al almacén | `RECIBIDO` |
| facturado | bool | Convertido en factura de gastos (informativo) | `FACTURADO` |
| epigrafe, deducible | | Se trasladan a la factura generada | `EPIGRAFE`, `DEDUCIBLE` |

**Reglas de negocio**

1. Editor idéntico al de gastos, pero **siempre con contenido** y con la casilla *Recibido*.
2. Se imprimen: tienen plantilla propia, *Copias*, *Imprimir* y *Configurar*.
3. No alteran el almacén salvo si están marcados *Recibido*; entonces suben existencias de **todo**
   el pedido (no hay recepción parcial).
4. Al facturar: si no estaba recibido, la factura de gastos da entrada; si lo estaba, no repite.
5. Con la opción "modificar precio de compra", el precio solo se actualiza si el pedido está
   recibido o al convertirlo en factura.
6. *Facturado* no debe marcarse a mano: se usa Operaciones → Facturar pedidos
   (ver `04-operaciones.md` §5). *Conmutar facturado* en el menú emergente.
7. Columna *S/F* con punto verde para los no facturados.
8. Enviar por correo-e al proveedor (deshabilitado si no tiene correo).

**Flujos** — Alta → imprimir/enviar → (al llegar) marcar *Recibido* → (al llegar la factura)
Facturar pedidos.

**Atajos y comportamiento de UI** — menú emergente / barra: Conmutar facturado, Listado,
Imprimir (1 copia), Correo-e, Facturar (Convertir), Guardar como PDF, Configurar.

**Mejoras para Factora**
- Recepciones parciales (albaranes de proveedor) con cantidades pendientes por línea.
- Generar pedido automáticamente desde stock mínimo (`Articulo.STOCKMIN`).
- Pedido de cliente separado de pedido a proveedor (ver 03 §0).

**Dudas abiertas**
- Desmarcar *Recibido* ¿retira las existencias que dio de alta?
- ¿Qué ocurre si se marca *Recibido* tras haber facturado?

---

## 3. Bienes de inversión

**Propósito.** Mantener el inmovilizado y calcular su amortización anual, bajas, ventas y
plusvalías/minusvalías. Alimenta el libro de bienes de inversión, la casilla de amortizaciones
del modelo 130 y el IVA deducible del 303.

**Datos** (`Bienes._bf`)

| campo | tipo | descripción | origen DBF |
|---|---|---|---|
| factura | texto(11) | Referencia de la factura de adquisición (¿serie+nº de gasto?) | `FACTURA` |
| fecha_comienzo | fecha | Inicio de uso (puede diferir de la compra) | `FCOMIENZO` |
| descripcion | texto(30) | Descripción del bien | `DESCRIPCIO` |
| base | decimal(14,2) | Valor de adquisición (base imponible) | `BASE` |
| iva | decimal(5,2) % | IVA soportado | `IVA` |
| porcentajes_amortizacion | lista por año | Rejilla de % anual | `LINEA` C200 (serializada, a confirmar) |
| fecha_baja | fecha? | Baja del bien | `FBAJA` |
| motivo_baja | enum | Venta / otro motivo | `MOTIVO` N1 |
| importe_venta | decimal(14,2) | Precio de enajenación si es venta | `VENTA` |
| otro_motivo | texto(25) | Descripción si no es venta | `OTRO` |
| variacion_patrimonial | decimal(14,2) | Plusvalía (+) / minusvalía (−) calculada | `VARPATRI` |
| moneda_euro | bool | | `EURO` |

**Reglas de negocio**

1. No tiene autonumeración (campo primario no autorrellenado).
2. El valor de adquisición debe incluir los gastos necesarios para la puesta en funcionamiento
   (transporte, aduanas, instalación) — principio del precio de adquisición.
3. Porcentaje anual de amortización introducido por el usuario dentro de los límites legales
   (tablas de coeficientes).
4. Mínimo 1 % anual (no se admiten periodos de 100 años o más); máximo 100 % (amortización total
   en un año, legal en ciertos casos, p. ej. libertad de amortización).
5. Si el porcentaje cambia en un año, el nuevo valor se aplica a todos los años siguientes.
6. Cuota anual = base × % del año, limitada al valor pendiente de amortizar
   (base − amortización acumulada). El bien termina cuando se amortiza al 100 %.
7. Primer y último año: prorrata temporal desde `FCOMIENZO` y hasta `FBAJA` (a confirmar: por días
   o por meses).
8. Baja: fecha de baja + importe de venta (si es enajenación) o motivo (si es otra causa).
   La amortización se detiene en la fecha de baja.
9. Variación patrimonial = importe de venta − (base − amortización acumulada a la baja).
   En bajas sin venta, importe de venta = 0 → minusvalía por el valor pendiente.
10. La variación patrimonial **no** se lleva a libros ni modelos automáticamente: el usuario debe
    emitir una factura de ingreso (venta) o registrar un gasto para reflejarla.
11. Modelo 130: los gastos deducibles del periodo incluyen la parte proporcional de las
    amortizaciones del periodo liquidado (desglosada).
12. Modelo 303: el IVA de los bienes se suma al IVA deducible (desmarcable). Para no duplicar, la
    factura de gasto del bien debería registrarse como *Sólo el IVA* o no deducible (ver dudas).
13. Libro de bienes de inversión por ejercicio; opción "solo amortizaciones" para ocultar bienes sin
    cuota en ese año (ese listado no es el oficial).
14. Regularización de IVA de bienes de inversión (art. 107–110 LIVA, prorrata durante 5/10 años):
    la ayuda no la menciona; FactuCont no parece implementarla.

**Flujos** — Insertar → fecha comienzo → descripción → base e IVA → % de amortización (rejilla)
→ Aceptar. Baja: editar → fecha de baja → venta o motivo → Aceptar (se calcula la variación).

**Atajos y comportamiento de UI** — editor simple con rejilla de porcentajes por año.

**Mejoras para Factora**
- Vincular el bien con la factura de gasto (FK) para tomar base/IVA y evitar el doble cómputo de
  IVA en el 303.
- Tabla oficial de coeficientes (RD 634/2015, tabla simplificada de estimación directa) para
  proponer el % máximo y validar el mínimo según periodo máximo.
- Cuadro de amortización persistido por ejercicio (calculado, revisable), con prorrata por días.
- Regularización de IVA de bienes de inversión y prorrata, si se aplica.
- Asiento/factura de venta del bien generado desde la baja.

**Dudas abiertas**
- Formato de `LINEA` (C200): ¿lista de % por año desde el de comienzo? ¿cuántos años caben?
- ¿Prorrata del primer año por días, meses o ninguna?
- ¿El IVA del bien se computa en el 303 en la fecha de comienzo de uso o de factura? ¿Se
  descuenta si la factura de gasto ya lo dedujo?
- Codificación de `MOTIVO` N1.
