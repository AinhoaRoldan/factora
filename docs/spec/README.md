# Especificación funcional

Redactada en sala limpia a partir de la ayuda y el manual de FactuCont 5 (y, desde la
tarea 0.2, de la observación de la demo). Describe **qué** debe hacer Factora; donde
FactuCont tiene un diseño mejorable, la sección *Mejoras para Factora* manda.

Cada módulo sigue la plantilla: Propósito · Datos · Reglas de negocio · Flujos ·
Atajos/UI · Mejoras para Factora · Dudas abiertas.

| # | Fichero | Contenido |
|---|---|---|
| 00 | [interfaz-general](00-interfaz-general.md) | Ventanas de fichero, búsqueda, editores, teclado, listados, menú Editar |
| 01 | [empresas-y-ejercicios](01-empresas-y-ejercicios.md) | Empresas, ejercicios, importación, copias |
| 02 | [maestros](02-maestros.md) | Artículos, clientes, proveedores, agentes |
| 03 | [documentos-de-venta](03-documentos-de-venta.md) | Facturas, albaranes, presupuestos, mostrador, cálculo de totales, Veri*factu |
| 04 | [operaciones](04-operaciones.md) | Conversión de documentos, rectificativas, reimpresión |
| 05 | [gastos-y-bienes](05-gastos-y-bienes.md) | Gastos, pedidos a proveedores, bienes de inversión |
| 06 | [bancos](06-bancos.md) | Cuentas, asientos, saldo, extracto |
| 07 | [fiscal](07-fiscal.md) | Modelos 303/130/111/115/347/390/180/190, libros registro |
| 08 | [listados](08-listados.md) | Tarifas, existencias, documentos, recibos, remesas |
| 09 | [estadistica-y-verifactu](09-estadistica-y-verifactu.md) | Consumos, beneficio, consulta Veri*factu |
| 10 | [formatos-de-impresion](10-formatos-de-impresion.md) | Modelo de formatos → plantillas Typst, variables |
| 11 | [correo-electronico](11-correo-electronico.md) | Envío de documentos y correo |
| 12 | [configuracion](12-configuracion.md) | Todas las opciones de configuración |
| 13 | [otros](13-otros.md) | Etiquetas, suprimir ejercicio, calculadora |
| 14 | [tallas-y-colores](14-tallas-y-colores.md) | Variantes de artículo |
| 15 | [trazabilidad](15-trazabilidad.md) | Lotes y caducidades |
| 16 | [codigos-de-barras](16-codigos-de-barras.md) | EAN-13, Code39, códigos compuestos |

Las dudas que requieren la demo están priorizadas en [../guion-demo.md](../guion-demo.md).

Aviso: lo relativo a normativa (Veri*factu, diseños de registro de la AEAT, fechas de
obligatoriedad) se redactó sin consultar las fuentes oficiales y debe verificarse antes
de implementar.
