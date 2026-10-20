# 07 — Fiscal: modelos de Hacienda y libros registro

> Fuente: ayuda de FactuCont 5, capítulo «El menú Contabilidad» (más referencias cruzadas a
> «El Editor de Gastos», «El fichero Bienes de inversión», «El Editor de Empresas» y
> «Configurar FactuCont»), y `re/esquema_tablas.txt`. Redacción propia (sala limpia).
>
> Convenciones:
> - **Doc. de venta** = registro de `Ingreso._bf` (facturas emitidas). **Tique** = registro de
>   `Mostrad._bf` (ventas en mostrador / facturas simplificadas). **Gasto** = `Gastos._bf`.
>   **Bien** = `Bienes._bf`.
> - Cada documento guarda hasta **5 tramos** de impuesto: `BASEn`, `IVAn` (%), `REn` (%) con
>   n = 1..5. Las cuotas no se guardan: se calculan como `BASEn × IVAn / 100` y
>   `BASEn × REn / 100` (ver Dudas generales).
> - Todos los importes se agregan con decimales exactos y redondeo a 2 decimales por cuota de
>   tramo (pendiente de confirmar en la demo cuál es el punto de redondeo).

## Dudas generales que afectan a todos los modelos

1. ¿Los `BASEn` se guardan ya netos del descuento general del documento (`DESCUENTO`) o hay
   que aplicarlo al agregar? ¿Y con `IVAINCL` = verdadero, la base guardada es neta de IVA?
2. ¿El período fiscal se asigna por `FECHA` (expedición) o por `FECHAOPERA` (fecha de
   operación)? Afecta al devengo en 303/130 y a los libros registro.
3. Codificación de `Gastos.DEDUCIBLE` (N 1): ¿0 = Sí, 1 = No, 2 = Sólo IVA? Codificación de
   `EPIGRAFE` (N 1) con 10 epígrafes: ¿índice 0..9?
4. ¿Dónde guarda FactuCont la configuración por ejercicio (cantidades a compensar del 303,
   coeficiente de gastos del 130, datos del declarante)? No aparece en el esquema DBF; buscar
   en ficheros INI/`._mt` de la empresa.
5. Tratamiento de facturas rectificativas (`RECTIFICA` relleno, bases negativas): ¿se suman
   tal cual en el período de su fecha?
6. ¿`Gastos.SINCONT` (gasto sin contenido) altera algo en las agregaciones fiscales, o sólo
   indica que el gasto no tiene líneas en `Conteni._bf`?

---

## Impresión de modelos en papel en blanco

**Propósito.** Algunos modelos se pueden imprimir en hoja A4 en blanco (en lugar de sobre el
impreso oficial preimpreso) gracias a un módulo de impresión que depende de software de la AEAT.

**Datos** — no tiene datos propios; usa los de cada modelo.

**Reglas de negocio**
1. Sólo disponible en los modelos que lo admiten; se reconoce por un botón «Imprimir (blanco)»
   con el logotipo de la AEAT.
2. Requiere impresora láser o de inyección ≥ 300 ppp y papel A4 obligatoriamente.
3. Requiere tener instalados los módulos de impresión de la AEAT correspondientes al ejercicio.
4. Para los resúmenes anuales (180, 190, 347, 390) es la **única** forma de impresión
   (no hay impresión sobre preimpreso).
5. La impresora usada es la seleccionada para listados («Seleccionar impresora»).
6. Opciones especiales de la impresora (doble cara, modo borrador/económico) deben estar
   desactivadas o el impreso no es válido.

**Flujos.** Abrir modelo → revisar datos → pulsar «Imprimir (blanco)» → imprimir A4.

**Atajos y UI.** Botón con icono AEAT.

**Mejoras para Factora**
- La presentación en papel de estos modelos está prácticamente extinguida: la vía real en 2026
  es la sede electrónica (formulario web, importación de fichero con el diseño de registro
  publicado por la AEAT, o presentación por lotes/colaborador social). Factora debe priorizar
  **generar el fichero con el diseño de registro vigente** y un **borrador PDF propio** marcado
  como «no válido para presentación».
- Versionar los diseños de registro por ejercicio (tabla de mapeo casilla ↔ cálculo) en lugar
  de depender de una DLL externa.

**Dudas abiertas**
- ¿Qué modelos admiten aún algún tipo de presentación no electrónica para personas físicas en
  2026? Confirmar con la AEAT antes de ofrecer impresión.

---

## Liquidar IVA (Modelo 303)

**Propósito.** Calcular la autoliquidación periódica de IVA (trimestral o mensual) a partir de
ventas, tiques, gastos y bienes de inversión, y generar los datos para su presentación.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Ejercicio | entero | Año liquidado | — |
| Frecuencia | enum {trimestral, mensual} | Periodicidad de la liquidación | UI |
| Período | 1T..4T / 01..12 | Período liquidado | UI |
| Computar tiques | bool (def. sí) | Incluir IVA de ventas en mostrador | UI, cuadro «Computar» |
| Computar bienes de inversión | bool (def. sí) | Incluir IVA de bienes | UI, cuadro «Computar» |
| Bases/cuotas devengadas RG | decimal por tipo | IVA repercutido, régimen general | `Ingreso.BASEn/IVAn`, `Mostrad.BASEn/IVAn` |
| Bases/cuotas de RE | decimal por tipo | Recargo de equivalencia repercutido | `Ingreso.BASEn/REn` |
| Bases/cuotas deducibles | decimal por tipo | IVA soportado deducible | `Gastos.BASEn/IVAn` con `DEDUCIBLE` ≠ No; `Bienes.BASE/IVA` |
| Resultado | decimal | Devengado − deducible − compensaciones | calculado |
| Destino negativo | enum {a devolver, a compensar} | Sólo si resultado < 0 | UI |
| Compensación arrastrada | decimal | Cantidad a compensar memorizada del ejercicio anterior | config. (ver Dudas generales 4) |
| Moneda | enum | Euro / peseta (heredado) | barra de estado |
| Delegación, NIF, nombre, apellidos, razón social | texto | Datos del declarante en el paso de presentación | `Empresa.NOMBRE`, `Empresa.CIF`, editable |
| Régimen RE de la empresa | bool | Inhabilita el modelo | `Empresa.RE` |

**Reglas de negocio**
1. La opción está **inhabilitada** si la empresa activa está acogida al recargo de
   equivalencia (`Empresa.RE` = verdadero).
2. El usuario elige frecuencia (trimestral/mensual) y navega entre períodos y ejercicios con
   «Anterior»/«Siguiente»; cada cambio recalcula todo.
3. **IVA devengado** = suma, agrupada por tipo de IVA, de las bases y cuotas de todas las
   facturas de venta (`Ingreso`) cuya fecha cae en el período, más las de los tiques
   (`Mostrad`) si «Computar tiques» está marcado.
4. Los tiques se incluyen **aunque no se hayan facturado** (desde la 5.4.0 los tiques son
   documento con valor contable propio). Si un tique se facturó con «Facturar ventas en
   mostrador», hay riesgo de doble cómputo (ver Dudas).
5. El devengado se presenta desglosado en **régimen general** (cuotas de IVA) y **recargo de
   equivalencia** (cuotas de RE repercutidas a clientes acogidos, `REn` > 0).
6. **IVA deducible** = suma, por tipo, de las cuotas de los gastos del período cuyo campo
   `DEDUCIBLE` sea «Sí» o «Sólo IVA». Los gastos con «No» no computan.
7. Se suma además el IVA de los bienes de inversión (`Bienes.BASE × IVA/100`) si «Computar
   bienes de inversión» está marcado.
8. Resultado = devengado (RG + RE) − deducible − cantidad a compensar de períodos/ejercicios
   anteriores.
9. Si el resultado es negativo el usuario elige «A devolver» o «A compensar».
10. Si el período es el **último del ejercicio** (4T o diciembre) y el resultado es negativo,
    aparece un indicador (triángulo rojo); al pulsarlo se **memoriza** la cantidad para
    compensarla automáticamente en el ejercicio siguiente.
11. En un ejercicio que está compensando una cantidad memorizada aparece un indicador junto a
    esa cantidad; al pulsarlo se **deja de compensar** (se anula la memoria).
12. El nombre del impuesto («IVA») y del recargo («RE») es configurable y se usa en rótulos.
13. Los importes se muestran en la moneda de la barra de estado (conmutable con F5).
14. Paso de «Presentar»: se abre una ventana intermedia donde el usuario puede **completar o
    corregir** cualquier dato antes de generar el fichero/impreso.
15. Validaciones del declarante: NIF de persona física debe terminar en letra; NIF de persona
    jurídica debe empezar por letra. Persona física: nombre y apellidos separados (hay botón de
    ayuda para partirlos); persona jurídica: sólo razón social.
16. Se recomienda verificar delegación, ejercicio y período antes de generar.
17. El programa y el módulo de la AEAT hacen comprobaciones, pero la corrección final es
    responsabilidad del declarante (se muestra aviso).
18. Salida: impreso (preimpreso o papel en blanco) y/o fichero de presentación generado por un
    módulo puente con el programa de ayuda de la AEAT del ejercicio correspondiente.

**Flujos**
1. Contabilidad → Liquidar IVA (Mod. 303).
2. Elegir frecuencia y período (Anterior/Siguiente).
3. Marcar/desmarcar «Computar» tiques y bienes.
4. Revisar cálculo; si negativo, elegir devolver/compensar; en último período, memorizar.
5. «Presentar» → ventana de datos del declarante → corregir → imprimir/generar fichero.

**Atajos y UI.** F5 conmuta moneda; Anterior/Siguiente recorren períodos; triángulos rojos
clicables para memorizar/anular compensación.

**Mejoras para Factora**
- Generar el fichero según el **diseño de registro del 303 vigente** (importable en el
  formulario de la sede) y mantener la tabla casilla↔cálculo versionada por ejercicio; nada de
  DLL puente.
- Guardar cada liquidación presentada (snapshot inmutable con justificante/CSV) y calcular
  automáticamente «cuotas a compensar de períodos anteriores» desde el histórico, también dentro
  del mismo ejercicio, no sólo al cambiar de año.
- Desglosar por tipos vigentes y por clave de operación (no sujetas, exentas, inversión del
  sujeto pasivo, intracomunitarias, rectificaciones) — la ayuda no las contempla; requiere
  modelar esos conceptos en el documento.
- Eliminar pesetas.
- Bloquear (o avisar) al editar documentos de un período ya liquidado.
- Validar NIF con dígito de control y distinguir NIF/NIE/CIF.

**Dudas abiertas**
- ¿Los tiques facturados con «Facturar ventas en mostrador» se cuentan dos veces (tique +
  factura resumen)? Comprobar en la demo.
- ¿El IVA de bienes de inversión se imputa al período de `FCOMIENZO` o al de la factura de
  compra (`Bienes.FACTURA`)? Si el bien también existe como gasto con «Sólo IVA», ¿hay doble
  deducción?
- ¿Se arrastran cuotas a compensar entre trimestres del mismo ejercicio?
- ¿Cómo trata el RE soportado en gastos (`Gastos.REn`)?
- Qué casillas exactas rellena: obtener del fichero/impreso generado por la demo; no inventar.
- ¿Qué pasa con documentos `EXENTO` = verdadero (¿base exenta o no sujeta?, ¿a qué casilla?).

---

## Pago fraccionado del IRPF (Modelo 130)

**Propósito.** Calcular el pago fraccionado trimestral del IRPF de empresarios y profesionales
en estimación directa a partir de ingresos, gastos y amortizaciones.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Ejercicio, trimestre | entero | Período | UI |
| Tipo de actividad | enum {empresarial/profesional, agrícola/ganadera/forestal/pesquera} | Selecciona la fórmula | UI |
| Coef. gastos de difícil justificación | % | Minoración opcional | UI |
| Incluir ventas en mostrador | bool (def. sí) | Suma tiques a ingresos | UI |
| Ingresos computables | decimal | Bases imponibles de ventas (+ tiques entre paréntesis) | `Ingreso.BASEn`, `Mostrad.BASEn` |
| Gastos deducibles | decimal | Bases de gastos deducibles + amortizaciones | `Gastos.BASEn` (`DEDUCIBLE` = Sí), `Bienes` |
| Amortizaciones del período | decimal | Parte proporcional, mostrada aparte | `Bienes.LINEA`, `FCOMIENZO`, `FBAJA` |
| Retenciones soportadas | decimal | Retenciones que nos practicaron los clientes | `Ingreso.RETENIDO` |
| Declarante | texto | Nombre/apellidos/NIF | `Empresa`, editable |

**Reglas de negocio**
1. El usuario sólo elige período y tipo de actividad; el resto lo calcula el programa.
2. Existen dos fórmulas: actividades empresariales/profesionales y actividades agrícolas,
   ganaderas, forestales o pesqueras (cálculo distinto).
3. **Ingresos computables** = bases imponibles de facturas de venta del período **más**, por
   omisión, las de ventas en mostrador (mostradas aparte entre paréntesis). Desmarcar «Ventas en
   mostrador» las excluye.
4. **Gastos deducibles** = bases de gastos con `DEDUCIBLE` = «Sí» (no «Sólo IVA» ni «No») más
   la parte proporcional al período de las **amortizaciones** de bienes de inversión (mostrada
   desglosada).
5. Coeficiente de gastos de difícil justificación: si se introduce, el programa avisa de que debe
   ser el legal y el **mismo en todos los trimestres** del ejercicio; aplicarlo en unos
   trimestres sí y en otros no produce cálculos erróneos (no se impide, sólo se avisa).
6. Retenciones e ingresos a cuenta: se toman de las retenciones practicadas en las facturas
   emitidas (`RETENIDO`).
7. Por normativa, el 130 es **acumulativo** desde el 1 de enero hasta el fin del trimestre y
   resta los pagos fraccionados de trimestres anteriores; la Factora debe reproducir esto (ver
   Dudas sobre si FactuCont lo hace).
8. Sólo personas físicas: el NIF debe terminar en letra; las personas jurídicas no pueden
   presentar este modelo.
9. Nombre y apellidos separados (botón de ayuda).
10. Opciones de impresión, configuración y moneda idénticas al 303 (F5 conmuta moneda).
11. «Presentar» abre la ventana intermedia de revisión/corrección y genera impreso/fichero
    mediante el módulo de la AEAT del ejercicio.

**Flujos.** Contabilidad → Pago fraccionado (130) → elegir trimestre y actividad → (coeficiente)
→ revisar → Presentar → corregir datos → imprimir/generar.

**Atajos y UI.** F5 moneda; Anterior/Siguiente; casilla «Ventas en mostrador».

**Mejoras para Factora**
- Guardar el coeficiente de difícil justificación **a nivel de ejercicio** (no por trimestre)
  para que sea imposible aplicarlo de forma incoherente; proponer el porcentaje y el tope legal
  vigentes en el ejercicio (tabla parametrizable, sin valores fijos en código).
- Calcular automáticamente pagos fraccionados previos del ejercicio desde el histórico de
  presentaciones.
- Contemplar minoraciones y deducciones del modelo (rendimientos bajos, vivienda, resultados
  negativos anteriores) como datos parametrizables por ejercicio.
- Generar fichero con el diseño de registro vigente.

**Dudas abiertas**
- ¿FactuCont calcula el 130 de forma acumulada desde enero o sólo con el trimestre?
- ¿Cómo prorratea la amortización al trimestre (días, meses, cuartas partes)?
- ¿Excluye de los gastos los epígrafes que no son actividad (p. ej. gastos con `DEDUCIBLE` =
  «Sólo IVA»)? ¿Y los gastos de bienes de inversión para no duplicar con la amortización?
- ¿La fórmula agrícola usa el volumen de ingresos (porcentaje sobre ingresos) como marca la
  norma?
- Casillas exactas: obtenerlas de la demo.

---

## Retenciones a cuenta (Modelo 111)

**Propósito.** Declarar trimestralmente las retenciones practicadas por la empresa sobre
rendimientos del trabajo y de actividades económicas (excluidos alquileres).

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Ejercicio, período | entero | Período | UI |
| Epígrafe del gasto | 1..10 | Clasificación | `Gastos.EPIGRAFE` |
| Nombres de epígrafes | texto | Configurables | `Empresa.EPIGRAFE1..10` |
| Base sujeta a retención | decimal | Base del gasto | `Gastos.BASEn` |
| % retención | decimal | | `Gastos.RETENCION` |
| Importe retenido | decimal | | `Gastos.RETENIDO` |
| Perceptor | NIF | Para contar perceptores | `Gastos.CIF` |

**Reglas de negocio**
1. Se agregan los gastos del período con retención (`RETENIDO` ≠ 0).
2. **Rendimientos del trabajo**: gastos cuyo epígrafe es de nóminas. El programa reconoce como
   tal el epígrafe cuyo **nombre** contiene «Nómina», «Sueldo» o «Salario» (también sus
   equivalentes en catalán, gallego y euskera). Por omisión es el epígrafe 1 «Sueldos y Salarios».
3. **Rendimientos de actividades económicas**: el resto de epígrafes con retención, **excepto**
   los de alquiler (nombre con «Alquiler» o «Arrendamiento»), que van al 115.
4. Para cada bloque se obtienen: nº de perceptores, suma de bases (importe de las percepciones)
   y suma de retenciones.
5. Opciones de impresión, configuración, moneda, presentación y validaciones del declarante
   iguales que en el 303 (persona física: NIF termina en letra; jurídica: empieza por letra).

**Flujos.** Contabilidad → Retenciones a cuenta (111) → período → revisar → Presentar →
corregir → imprimir/generar.

**Atajos y UI.** F5 moneda; Anterior/Siguiente.

**Mejoras para Factora**
- Sustituir la detección por palabras del nombre del epígrafe por un **atributo explícito**
  del epígrafe (tipo fiscal: trabajo / actividad profesional / arrendamiento / ninguno). Renombrar
  un epígrafe no debe cambiar la fiscalidad sin querer.
- Distinguir percepciones dinerarias y en especie, y claves de perceptor, si se quiere cubrir el
  190 con rigor.

**Dudas abiertas**
- ¿Cómo cuenta el nº de perceptores (NIF distintos, nombres distintos, nº de facturas)?
- ¿Base = suma de `BASEn` o sólo la base sujeta (`RETENIDO / RETENCION × 100`)?
- ¿Detecta también palabras en el epígrafe 2 «Seguridad Social» (no debería computar)?
- Casillas exactas: confirmar con la demo.

---

## Retenciones por arrendamientos (Modelo 115)

**Propósito.** Declarar trimestralmente las retenciones practicadas en alquileres de inmuebles
urbanos.

**Datos.** Igual que el 111, filtrando el epígrafe de alquileres.

**Reglas de negocio**
1. Sólo computan gastos del período cuyo epígrafe es de alquiler (nombre con «Alquiler» o
   «Arrendamiento», también en lenguas cooficiales). Por omisión, epígrafe 5 «Alquileres».
2. Cualquier otra retención se ignora.
3. Se obtienen nº de perceptores (arrendadores), suma de bases y suma de retenciones.
4. Presentación, validaciones y moneda como el 303/111.

**Flujos.** Contabilidad → Retenciones por arrendamientos (115) → período → Presentar.

**Atajos y UI.** Como 111.

**Mejoras para Factora.** Atributo fiscal explícito en el epígrafe; marcar en el proveedor
si es arrendador y la referencia catastral del inmueble (necesaria para el 180).

**Dudas abiertas.** Igual que 111 (conteo de perceptores, base).

---

## Libros de facturas (libros registro)

**Propósito.** Emitir los libros registro de facturas emitidas, de documentos sustitutivos
(tiques) y de facturas recibidas (gastos), con formato de listado.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Libro | enum {emitidas, sustitutivos, recibidas} | Fichero origen | `Ingreso`, `Mostrad`, `Gastos` |
| Serie | texto | Serie a listar | prefijo de `NUMERO` (ver doc. de series) |
| Fecha inicial / final | fecha | Rango de apuntes | UI |
| Acumular desde | fecha | Inicio del «Suma anterior» | UI |
| Numerar desde | entero (def. 1) | Nº de la primera página | UI |
| Marcar no deducibles | bool | Asterisco en gastos no deducibles | UI (sólo recibidas) |
| Incluir nº fra. proveedor | bool | Columna con `NUMFACTURA` | UI (sólo recibidas) |
| Epígrafe único | 1..10 / todos | Filtra un epígrafe | UI (sólo recibidas) |
| Fecha, número, titular, NIF, base, %IVA, cuota, RE, retención, total | — | Columnas | `FECHA`, `NUMERO`, `NOMBREF`, `CIF`, `BASEn`, `IVAn`, `REn`, `RETENIDO` |

**Reglas de negocio**
1. Salida como listado: Visualizar, Imprimir o Publicar (HTML / correo).
2. Se listan los documentos de la serie elegida con fecha entre la inicial y la final.
3. Los documentos con fecha entre «Acumular desde» y el día anterior a la fecha inicial no se
   imprimen, pero sus importes forman la primera línea **«Suma anterior»**. Esto permite
   imprimir el libro **por fragmentos** manteniendo los acumulados.
4. Paginación: la primera página lleva el número indicado en «Numerar desde» (1 por omisión),
   para que las impresiones fragmentadas tengan numeración continua.
5. Cada página termina con suma y sigue (acumulados arrastrados).
6. Libro de recibidas: los gastos no deducibles pueden marcarse con un **asterisco** delante del
   número de justificante; se suman en el libro pero no influyen en IVA/IRPF.
7. Libro de recibidas: opcionalmente incluye el nº de factura del proveedor (`NUMFACTURA`) y
   puede limitarse a un solo epígrafe.
8. Libro de recibidas a **doble página** (izquierda/derecha, para encuadernar): izquierda con
   fecha, nº de justificante, proveedor y NIF, importe e IVA; derecha con el desglose del
   importe en columnas por epígrafe de gasto (10 columnas, títulos configurables).
9. Moneda según barra de estado (F5).

**Flujos.** Contabilidad → Libros de facturas → elegir libro, serie, fechas, acumular desde,
numerar desde (+ opciones de gastos) → Visualizar/Imprimir/Publicar.

**Atajos y UI.** F5 moneda; atajos del visualizador (ver 08-listados, «Comportamiento común»).

**Mejoras para Factora**
- Exportar los libros registro de IVA/IRPF en el **formato unificado publicado por la AEAT**
  (Orden HAC/773/2019; hoja de cálculo/CSV), que es lo que piden en requerimientos.
- Renombrar «documentos sustitutivos» a **facturas simplificadas** (terminología del RD
  1619/2012, vigente).
- Incluir libro de bienes de inversión en el mismo exportador.
- Las empresas en SII llevan los libros en la sede: fuera de alcance, pero documentar.

**Dudas abiertas**
- ¿Cómo se determina la serie (prefijo de `NUMERO`, campo aparte en otro fichero)?
- ¿El libro de emitidas incluye rectificativas mezcladas o en su serie?
- Columnas exactas de cada libro y si desglosa los 5 tramos de IVA en líneas o columnas.

---

## Libro de bienes de inversión

**Propósito.** Listar por ejercicio los bienes de inversión con su tabla de amortización,
bajas y resultado patrimonial.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Ejercicio | entero | Año a listar | UI |
| Sólo amortizaciones | bool | Omitir bienes sin amortización ese año | UI |
| Factura | texto | Referencia de la factura de compra | `Bienes.FACTURA` |
| Comienzo de uso | fecha | Inicio de la amortización | `Bienes.FCOMIENZO` |
| Descripción | texto | | `Bienes.DESCRIPCIO` |
| Base, % IVA | decimal | Valor de adquisición | `Bienes.BASE`, `Bienes.IVA` |
| Tabla de % de amortización | serie anual | Porcentaje por año | `Bienes.LINEA` (C 200, probablemente serializado) |
| Fecha de baja | fecha | | `Bienes.FBAJA` |
| Motivo de baja | enum | Venta u otro | `Bienes.MOTIVO` |
| Importe de venta | decimal | Si enajenación | `Bienes.VENTA` |
| Otro motivo | texto | Si no es venta | `Bienes.OTRO` |
| Variación patrimonial | decimal | Plus/minusvalía | `Bienes.VARPATRI` |

**Reglas de negocio** (incluye las del editor de bienes que alimentan el libro)
1. El usuario sólo indica el ejercicio; moneda conmutable con F5.
2. «Sólo amortizaciones» excluye los bienes que no amortizan ese año; ese listado **no** es el
   libro legal (se advierte).
3. Valor amortizable = base imponible de adquisición (deben incluirse transporte, instalación,
   etc. según el principio de precio de adquisición; lo introduce el usuario).
4. La amortización empieza en la fecha de comienzo de uso, que puede no coincidir con la compra.
5. Porcentaje anual dentro de límites legales; si cambia un año, el nuevo porcentaje se aplica
   también a los años siguientes y el programa recalcula la tabla.
6. Porcentaje mínimo 1 % (no se admiten planes de más de 100 años); se admite el 100 %
   (amortización total) cuando la ley lo permite.
7. Baja anticipada: requiere fecha de baja y, si es venta, importe; si no, motivo.
8. Con la baja se calcula la ganancia o pérdida patrimonial (`VARPATRI`), que aparece en el
   libro, pero **no se contabiliza** como ingreso/gasto salvo que el usuario registre la factura.
9. Las amortizaciones del período alimentan el 130; el IVA del bien, el 303.

**Flujos.** Contabilidad → Libro de bienes de inversión → ejercicio → (sólo amortizaciones) →
Visualizar/Imprimir/Publicar.

**Atajos y UI.** F5 moneda.

**Mejoras para Factora**
- Tablas de coeficientes oficiales de amortización (simplificada / tabla general) como
  datos de referencia para proponer y validar el porcentaje.
- Prorrateo diario explícito y visible.
- Regularización del IVA de bienes de inversión (prorrata, 5/10 años) — fuera de la ayuda; anotar
  como futura.
- Al dar de baja por venta, ofrecer crear la factura de venta correspondiente.

**Dudas abiertas**
- Formato de `Bienes.LINEA` (C 200): ¿lista de porcentajes por año?
- ¿Prorrateo del primer y último año por días o por meses?
- ¿Cálculo exacto de `VARPATRI` (venta − (valor − amortización acumulada))?
- Valores de `MOTIVO` (N 1).

---

## Libros para el contable

**Propósito.** Listado de comprobación de emitidas, tiques o recibidas con los importes de cada
documento repartidos en columnas por porcentaje de IVA, RE y retención, para pasar a una
contabilidad de partida doble sin manejar las facturas.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Tipo de documento | enum {emitidas, tiques, recibidas} | | `Ingreso`, `Mostrad`, `Gastos` |
| Período / serie | — | Filtros (ver Dudas) | UI |
| Número, fecha | — | | `NUMERO`, `FECHA` |
| Titular: nombre, código, NIF | — | | `NOMBREF`, `CIF`, código de cliente/proveedor |
| Columnas por % IVA | decimal | Base y cuota por cada tipo distinto | `BASEn`, `IVAn` |
| Columnas por % RE | decimal | | `REn` |
| Columnas por % retención | decimal | | `RETENCION`, `RETENIDO` |

**Reglas de negocio**
1. Una línea por documento.
2. Se crea una columna por cada **porcentaje distinto** de IVA, de RE y de retención que
   aparezca en los documentos listados (columnas dinámicas).
3. Cada importe del documento se coloca en la columna de su porcentaje.
4. Totales por columna al final (y suma y sigue por página, como el resto de listados).

**Flujos.** Contabilidad → Libros para el contable → tipo, filtros → Visualizar/Imprimir/Publicar.

**Atajos y UI.** F5 moneda.

**Mejoras para Factora.** Exportación CSV/Excel y a formatos de importación de programas de
contabilidad habituales (asientos con cuentas configurables 430/700/477/400/600/472/4751).

**Dudas abiertas**
- Filtros exactos de la ventana (¿serie, fechas, cliente?).
- ¿De dónde sale el «código» del titular, si los documentos sólo guardan `NOMBREF`?

---

## Reordenar gastos

**Propósito.** Renumerar los gastos de una serie en orden cronológico, porque se suelen
introducir según llegan y no por fecha.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Serie | texto | Serie a reordenar | UI |
| Ejercicio / número inicial | texto | Primer número de la nueva secuencia | UI |
| Número | texto | Se reasigna | `Gastos.NUMERO` |
| Fra. del proveedor | texto | **No** se toca | `Gastos.NUMFACTURA` |

**Reglas de negocio**
1. Ordena los gastos de la serie por fecha y reasigna `NUMERO` de forma correlativa a partir
   del número inicial.
2. `NUMFACTURA` (número de la factura real del proveedor) no se modifica.
3. Sólo actúa sobre la serie seleccionada; para varias series hay que repetir.
4. Se recomienda copia de seguridad previa (Factora: hacerla automáticamente).
5. Error **«Solapamiento en el gasto nº X»**: al asignar el número X ya existe otro gasto con
   ese número fuera del conjunto reordenado (p. ej. un gasto con la numeración del año pero con
   fecha de otro año, que queda fuera del filtro y bloquea el número). Se aborta; el usuario debe
   corregir la fecha y repetir.
6. Error **«El número inicial es demasiado pequeño»**: la longitud del número inicial no se
   amplía; si la secuencia no cabe en los dígitos disponibles (p. ej. `A001` admite 999), se
   aborta.

**Flujos.** Contabilidad → Reordenar gastos → serie y número inicial → confirmar → resultado o
error.

**Atajos y UI.** Ninguno específico.

**Mejoras para Factora**
- Operación transaccional (todo o nada) con copia automática.
- Actualizar referencias dependientes (plazos `Plazos.REFERENCIA`, líneas `Conteni.RFALIN`,
  bienes `Bienes.FACTURA`) — o mejor, usar ID internos y que el número sea sólo un atributo.
- Vista previa del antes/después.
- Desaconsejar reordenar periodos ya declarados.

**Dudas abiertas**
- ¿Cómo se delimita el ejercicio (por fecha o por prefijo del número)?
- ¿Actualiza `Plazos` y `Conteni` al renumerar?
- ¿Criterio de desempate entre gastos con la misma fecha (orden de entrada, número antiguo)?

---

## Clientes/proveedores que superan cantidad

**Propósito.** Relación de clientes o proveedores cuyo volumen de operaciones en un período
supera un importe; base de consulta del modelo 347.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Tipo | enum {clientes, proveedores} | | UI |
| Período | fechas | | UI |
| Cantidad a superar | decimal (def. 3.005,06 €) | Umbral | UI |
| Titular, NIF, total | — | | `NOMBREF`, `CIF`, totales de documentos |

**Reglas de negocio**
1. Umbral por omisión: 3.005,06 € (equivalente histórico a 500.000 pesetas, umbral del 347).
   Se puede poner cualquier otro valor a efectos consultivos.
2. Se lista cada titular cuyo total de facturación en el período **supera** (estrictamente) el
   umbral.
3. Para proveedores se **excluyen** los gastos de los epígrafes «Sueldos y Salarios» y
   «Seguridad Social» (mismo criterio que el 347).
4. Moneda conmutable; el umbral se introduce en la moneda activa.
5. Salida: Visualizar, Imprimir, Publicar.

**Flujos.** Contabilidad → Clientes/proveedores que superan cantidad → tipo, período, umbral →
salida.

**Atajos y UI.** F5 moneda.

**Mejoras para Factora.** Agrupar por NIF (no por nombre); desglose trimestral; ver 347.

**Dudas abiertas**
- ¿Agrupa por NIF o por nombre? ¿Importe con IVA (como exige el 347) o base?
- ¿Para clientes incluye albaranes no facturados o tiques?
- ¿La exclusión de epígrafes es por posición (1 y 2) o por nombre?

---

## Resúmenes anuales de Hacienda (180, 190, 347, 390)

**Propósito.** Asistentes para preparar las declaraciones informativas/resúmenes anuales:
180 (retenciones por arrendamientos), 190 (retenciones de trabajo y actividades), 347
(operaciones con terceros) y 390 (resumen anual de IVA).

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Datos generales del declarante | texto | Paso 1 del asistente | `Empresa`, editable |
| 180: arrendadores, bases, retenciones | — | Gastos de epígrafe Alquileres | `Gastos` |
| 190: perceptores, percepciones, retenciones | — | Gastos de trabajo y actividades | `Gastos` |
| 347: terceros, importes anuales | — | Clientes y proveedores > umbral | `Ingreso`, `Gastos` |
| 390: resumen de IVA del año | — | Agregación anual del 303 | `Ingreso`, `Mostrad`, `Gastos`, `Bienes` |

**Reglas de negocio**
1. Sin diálogo previo: se entra directamente al asistente, ya cargado con la información que el
   programa tiene.
2. Asistente por pasos con Anterior/Siguiente: paso 1 datos generales; pasos intermedios ≈ una
   hoja de la declaración cada uno; último paso imprime.
3. Impresión **sólo en papel en blanco** (no preimpreso), con la impresora de listados.
4. En el último paso puede generarse un **fichero de exportación** para los programas de ayuda
   de la AEAT, por si hay apartados que el asistente no cubre.
5. Todo lo introducido o modificado a mano **se pierde al salir** del asistente (no se guarda).
6. Cada paso muestra instrucciones de ayuda.
7. 180: sólo considera gastos cuyo epígrafe sea Alquileres.
8. 190: los datos detallados de empleados no existen en el programa; el usuario debe teclearlos.
9. 347: excluye epígrafes Sueldos y Salarios y Seguridad Social; umbral 3.005,06 €.
10. Se advierte que la responsabilidad de la declaración es de quien la presenta.

**Flujos.** Contabilidad → Resúmenes anuales → modelo → recorrer pasos → imprimir / exportar.

**Atajos y UI.** Asistente (Anterior/Siguiente/Imprimir).

**Mejoras para Factora**
- **Guardar borradores** de cada declaración por ejercicio (lo manual no debe perderse).
- Datos de perceptores (clave, subclave, NIF, provincia) en la ficha de proveedor/empleado para
  el 190, y referencia catastral/situación del inmueble para el 180.
- 347: agrupar por NIF, importes con IVA, **desglose trimestral**, excluir operaciones ya
  declaradas en otros modelos (p. ej. arrendamientos con retención, que van al 180; importaciones;
  intracomunitarias del 349), marcar arrendamientos de local y cobros en metálico > umbral. Todo
  ello parametrizado por ejercicio.
- 390: obtenerlo agregando las liquidaciones 303 del año guardadas, y comprobar si la empresa
  está exonerada (supuestos de exoneración vigentes según ejercicio, p. ej. obligados al SII).
- Generar los ficheros con los diseños de registro vigentes (presentación electrónica
  obligatoria para estos modelos).

**Dudas abiertas**
- Pasos exactos de cada asistente y qué casillas precarga: revisar en la demo.
- ¿Formato del fichero de exportación (BOE / programa de ayuda)?
- 347: ¿incluye tiques? ¿agrupa por NIF? ¿desglose trimestral?
- 390: ¿incluye prorrata, regímenes especiales? Probablemente no.

---

## Reglas fijadas en Factora (implementación)

Código: `crates/factora-core/src/fiscal/` (cálculo puro), `crates/factora-app/src/fiscal.rs` y
`bienes.rs` (casos de uso), migración `0005_fiscal.sql`, herramientas MCP `fiscal_*`, pantalla
«Contabilidad». Solo cálculo, libros y CSV: no hay presentación, certificados ni fichero AEAT.

**Cómputo de documentos** (responde a las dudas generales 2 y 5 y a la de doble cómputo de tiques)
1. Computan facturas y tiques **emitidos** (libro de emitidas) y gastos (recibidas). Borradores y
   anulados no computan.
2. Periodo por **fecha de expedición** (`fecha`), como FactuCont. `fecha_operacion` solo se informa
   en los libros. TODO: devengo por fecha de operación si difiere.
3. Rectificativas: computan con su signo (bases negativas) en el periodo de **su** fecha.
4. Un tique **ya facturado** (con destino) no computa; lo hace la factura. Si se anula esa factura,
   el tique vuelve a computar.
5. Bases e importes ya vienen netos de descuento y sin IVA (el cálculo de documentos los guarda así).

**Modelo 303** (trimestral; también se puede ver el año)
- Devengado por tipo de IVA (bases al 0 % aparte, informativas); recargo de equivalencia por tipo
  de recargo; casilla «computar tiques» (por defecto sí).
- Deducible: cuota de IVA (no el recargo) de los gastos **deducibles**. Gastos vinculados a un bien
  de inversión → línea de bienes de inversión; bienes sin gasto vinculado → su cuota
  (`valor × IVA %`) en el periodo de su **fecha de adquisición**. Así no hay doble deducción.
- Resultado = devengado − deducible − cuotas a compensar aplicadas (como mucho hasta dejarlo a 0).
  Resultado negativo → «a compensar» en el periodo siguiente; en el **4T**, con «solicitar
  devolución», se aplica todo lo pendiente y se devuelve.
- Cuotas a compensar de periodos anteriores = las **guardadas** del trimestre anterior (también
  del 4T del año anterior, como la memoria de FactuCont) o, si no se guardó y es del mismo
  ejercicio, las recalculadas. Se pueden teclear a mano (`cuotas_a_compensar`).
- Empresa en recargo de equivalencia: se calcula pero se avisa de que no presenta 303.
- Casillas citadas en la interfaz (contrastadas con el modelo vigente): 27 total devengado,
  28-29 deducible en operaciones interiores corrientes, 30-31 en bienes de inversión, 45 total a
  deducir, 46 resultado del régimen general. **TODO**: las casillas de cada tipo de devengo, del
  recargo y de compensaciones (78/87/110…) cambian entre ejercicios; se muestran con nombres
  descriptivos hasta versionar el diseño de registro.

**Modelo 130** (solo trimestral; acumulado desde el 1 de enero)
- 01 ingresos = bases de facturas (+ tiques, opcional); 02 gastos = bases de gastos deducibles
  (sin los vinculados a bienes) + amortizaciones del 1 de enero al fin del trimestre; 03 = 01 − 02;
  04 = 20 % de 03 si es positivo; 05 = pagos de trimestres anteriores (resultados **positivos**
  guardados o, si no, recalculados); 06 = retenciones de las facturas emitidas; 07 = 04 − 05 − 06.
- Empresa en recargo de equivalencia: el IVA y el recargo soportados son gasto.
- Aviso si el NIF de la empresa no es de persona física. Sin minoraciones (13-16): TODO.

**Modelos 111 y 115 / 190 y 180**
- Gastos con retención ≠ 0 del periodo, deducibles o no. Clasificación por **nombre del epígrafe**
  (trait `ClasificadorEpigrafes`, sustituible por un atributo explícito): alquiler/arrendamiento
  (y equivalentes cooficiales) → 115/180; nómina/sueldo/salario → 111/190 trabajo (clave A);
  resto → 111/190 actividades económicas (clave G).
- Percepciones = base imponible del gasto; perceptores = NIF distintos (o nombre si no hay NIF).
- 180/190: detalle por perceptor del año y retenciones de cada trimestre para cuadrar.

**Modelo 347 y «superan cantidad»**
- Agrupación por NIF (o nombre) y lado: clientes clave B (facturas), proveedores clave A (gastos).
  Importe = total con IVA y recargo, sin restar retención; rectificativas restan. Desglose por
  trimestre natural.
- Fuera siempre: tiques y gastos de epígrafes de nóminas y Seguridad Social. En el 347 además las
  operaciones con retención. Umbral 3.005,06 € estrictamente superado; en «superan cantidad»
  el umbral y el periodo los elige el usuario.

**Modelo 390**: el 303 aplicado al año entero (compensaciones del 4T anterior guardado) y el
resultado de cada trimestre (guardado o recalculado). Volumen de operaciones = bases devengadas.

**Bienes de inversión** (resuelve las dudas de 05 §3)
- % anual entre 1 y 100, o años de vida útil (% = 100 / años, 4 decimales).
- Prorrata **por días**: devengo diario `valor × % / días del año`, desde el inicio de uso hasta la
  baja (incluidos). Año completo = cuota anual exacta; cada cuota redondeada y limitada a lo
  pendiente; el último año completa el valor.
- Variación patrimonial = importe de venta − (valor − amortización acumulada hasta la baja); no
  genera documentos.
- Un gasto solo puede originar un bien; al vincularlo se copian proveedor y nº de factura.

**Liquidaciones guardadas**: tabla `liquidaciones` (modelo, ejercicio, periodo, resultado,
a_compensar, fecha); guardar sustituye; borrar = «dejar de compensar».

**Reordenar gastos**: por ejercicio y serie, ordena por (fecha, número actual, alta) y numera desde
el número inicial (por defecto 1), en una transacción. No toca `referencia_externa` ni otros tipos.
Al ser el ejercicio el año de la fecha no hay «solapamiento». Opción de simular.

**CSV** (separador `;`, coma decimal, fechas DD/MM/AAAA, BOM UTF-8, CRLF)
- Libro registro: una fila por documento y tipo de IVA; retención y total solo en la primera fila.
- Libro para el contable: una fila por documento, columnas dinámicas por % de IVA (base y cuota),
  % de recargo y % de retención, y fila TOTAL.
- Libro de bienes de inversión del ejercicio.
- TODO: formato unificado de la Orden HAC/773/2019 y ficheros con diseño de registro AEAT.

---

## Notas de normativa vigente (2026) a revisar

- **Veri\*factu** (RD 1007/2023 — Reglamento de requisitos de los sistemas informáticos de
  facturación — y Orden HAC/1177/2024 de especificaciones técnicas): no afecta al cálculo de
  los modelos, pero los libros registro y el 303 deberán cuadrar con los registros enviados. Ver
  `09-estadistica-y-verifactu.md`.
- **Fechas de obligatoriedad** de Veri\*factu: aplazadas varias veces (RD 254/2025 y después
  RDL 15/2025, que según la información disponible las llevó a 2027). **Verificar** la fecha
  vigente antes de fijar plazos en la app.
- **SII**: las empresas obligadas llevan los libros en la sede y están exoneradas de 347/390;
  Factora apunta a pymes fuera del SII, pero debe detectarlo en la configuración.
- **Formato de libros registro**: Orden HAC/773/2019 (formato unificado IVA/IRPF).
- **Terminología**: «documentos sustitutivos» y «tiques» → «facturas simplificadas»
  (RD 1619/2012).
