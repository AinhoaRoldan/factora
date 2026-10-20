# 06 — Bancos

> Especificación funcional de sala limpia. Fuente: ayuda de FactuCont 5, capítulo "El menú
> Bancos" (y la nota de "Ficheros de bancos" en "El menú Ficheros"), y `re/esquema_tablas.txt`.
> Redacción propia.

Índice:
1. Cuentas bancarias (abrir, crear, renombrar, borrar)
2. Asientos (movimientos) de una cuenta
3. Saldo
4. Extracto

---

## 1. Cuentas bancarias

**Propósito.** Llevar tantas cuentas corrientes o de caja como se quiera, cada una como un
fichero independiente de movimientos. Los bancos son un módulo **aislado**: no se enlazan con
facturas, cobros ni recibos.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| nombre_cuenta | texto | Código o nombre libre (p. ej. nombre de la entidad o el número de cuenta) | nombre del fichero DBF de la cuenta (una tabla `Bancos._bf` por cuenta, a confirmar) |

**Reglas de negocio**

1. Cada cuenta es un fichero propio con la estructura de `Bancos._bf`.
2. Crear: se teclea un código o nombre; el botón *Crear cuenta* solo se habilita si el texto es
   válido y no coincide con una cuenta existente. Tras crearla se abre automáticamente.
3. Abrir: elegir de la lista *Disponibles* (o teclear) y *Abrir cuenta*, o doble clic. Se pueden
   tener varias cuentas abiertas a la vez, cada una en su ventana de fichero.
4. Renombrar: elegir la cuenta → *Renombrar cuenta* → nuevo nombre.
5. Borrar: elimina el fichero del disco; **irreversible**.
6. No hay entrada en el menú Ficheros para bancos; todo está en el menú *Bancos*.

**Flujos** — Bancos → Abrir una cuenta → crear / abrir / renombrar / borrar.

**Atajos y comportamiento de UI** — doble clic abre la cuenta.

**Mejoras para Factora**
- Cuenta como entidad (`cuenta_bancaria`: nombre, IBAN validado, BIC, entidad, saldo inicial,
  fecha de apertura, activa) en la base de datos de la empresa, no un fichero por cuenta.
- Borrado lógico (archivar) en lugar de borrado físico.
- Vincular cobros/pagos de vencimientos y remesas SEPA con la cuenta (conciliación).
- Reutilizar la cuenta de la empresa (`Empresa.CCC/BIC`) como cuenta de cobro de remesas.

**Dudas abiertas**
- ¿Cómo nombra FactuCont el fichero de cada cuenta (¿derivado del nombre tecleado?) y dónde lo
  guarda (por empresa, por ejercicio o global)?
- ¿Qué caracteres se consideran "texto válido" para el nombre de cuenta?

---

## 2. Asientos de una cuenta

**Propósito.** Registrar movimientos (ingresos y cargos) de la cuenta.

**Datos** (`Bancos._bf`)

| campo | tipo | descripción | origen DBF |
|---|---|---|---|
| fecha | fecha | Fecha del movimiento | `FECHA` D |
| concepto | texto(36) | Concepto (lista de conceptos bancarios configurable) | `CONCEPTO` C36 |
| importe | decimal(14,2) con signo | Positivo = entrada, negativo = salida (a confirmar) | `IMPORTE` N14,2 |
| moneda_euro | bool | Importe en euros o pesetas | `EURO` L |

**Reglas de negocio**

1. Ventana de fichero estándar (búsqueda, orden, editor, menú emergente) como el resto de ficheros.
2. Editor con *Fecha*, *Concepto* e *Importe*.
3. Importes en euros o pesetas (para movimientos anteriores a 2002); saldo y extracto convierten a
   la moneda solicitada.
4. Lista desplegable de *conceptos bancarios* configurable por empresa (Opciones → Listas), sin
   impedir texto libre.
5. Orden por *Fecha* o por *Concepto*. Con orden por fecha, los movimientos del mismo día aparecen
   en el orden en que se introdujeron; ese orden no se puede cambiar después.
6. No hay autonumeración (el fichero no tiene campo primario autorrellenado).
7. Menú emergente: *Saldo* y *Extracto*; el botón *Listado* de la barra abre el *Extracto*.

**Flujos** — Abrir cuenta → Insertar → fecha, concepto, importe → Aceptar.

**Mejoras para Factora**
- Orden explícito dentro del día (campo `orden`) editable; columna de saldo acumulado en la lista.
- Importación de extractos Norma 43 (AEB/CSB 43) y CAMT.053; conciliación con vencimientos.
- Campos adicionales: fecha valor, referencia, documento vinculado, categoría.
- Solo euros (pesetas convertidas en el importador).

**Dudas abiertas**
- ¿El signo del importe es la única forma de distinguir debe/haber?
- ¿El orden de inserción se conserva en el DBF por número de registro? (Importante para el
  importador.)

---

## 3. Saldo

**Propósito.** Consulta rápida del saldo de la cuenta activa a una fecha.

**Reglas de negocio**

1. Solo habilitado cuando la ventana activa es una cuenta bancaria.
2. Saldo a fecha F = Σ importe de los movimientos con fecha ≤ F (convertidos a la moneda elegida).
3. No hay saldo inicial separado: debe registrarse como un movimiento.

**Flujos** — Con la cuenta activa: Bancos → Saldo (o menú emergente) → fecha → resultado.

**Mejoras para Factora** — saldo siempre visible en la cabecera de la cuenta y gráfico de
evolución.

**Dudas abiertas** — ¿Fecha propuesta = hoy?

---

## 4. Extracto

**Propósito.** Listado de movimientos de la cuenta entre dos fechas.

**Reglas de negocio**

1. Funciona como cualquier listado (vista previa, impresión, exportación según el capítulo de
   listados).
2. Parámetros: fecha inicial, fecha final, moneda.
3. Se espera: saldo anterior a la fecha inicial, movimientos ordenados por fecha (y orden de
   inserción) con saldo acumulado, y saldo final (a confirmar en la demo).
4. Botón *Agilizar* para acelerar el cálculo (efecto exacto desconocido).

**Flujos** — Bancos → Extracto (o botón Listado) → fechas y moneda → ver/imprimir.

**Mejoras para Factora** — exportación CSV/XLSX/PDF; filtros por concepto e importe.

**Dudas abiertas**
- ¿Qué hace exactamente *Agilizar* (¿caché de saldo anterior, índice?)?
- ¿El extracto muestra saldo anterior y acumulado por línea?
