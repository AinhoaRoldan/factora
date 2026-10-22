# Esquemas de VERI*FACTU de la AEAT

Copias **sin modificar** de los esquemas y el WSDL que publica la Agencia Tributaria para los
desarrolladores de sistemas informáticos de facturación (versión 1.0 del servicio web, documento
técnico v1.0.3). Solo se usan en las pruebas (validación con `xmllint`); el programa no los carga.

Fuente: <https://prewww2.aeat.es/static_files/common/internet/dep/aplicaciones/es/aeat/tikeV1.0/cont/ws/>
(las direcciones están en el apartado 7 del documento «Veri-Factu_Descripcion_SWeb.pdf» de
<https://sede.agenciatributaria.gob.es/Sede/iva/sistemas-informaticos-facturacion-verifactu/informacion-tecnica.html>).
Descargados el 22/10/2026. **No son la fuente oficial**: la fuente oficial es la sede de la AEAT.

| Fichero | SHA-256 |
|---|---|
| `SuministroLR.xsd` (envío: `RegFactuSistemaFacturacion`) | `cbdac8d427cc5ab5d77ca48974cab0f35d6bb819c4c66db361681e3710aeba36` |
| `SuministroInformacion.xsd` (tipos: registros de alta y anulación) | `ee4c1655175644de44c4c25055ffeb8e5f4bb4bc3834ce8254d4222ef18c8aa1` |
| `RespuestaSuministro.xsd` (respuesta al envío) | `82acf80f785643caac13087aae66808ed721a13f08ca5218cf8ae81b695549ef` |
| `ConsultaLR.xsd` (consulta de registros) | `bf2cdb8fc4b95b291757a72b76d8fffca06a6d30d9329122ca2fd6b2d5f8f1b1` |
| `RespuestaConsultaLR.xsd` (respuesta a la consulta) | `de35063acb8d9ba0d6ae51acc6b595de9c2b12333250e95e13108ef5f2670d45` |
| `SistemaFacturacion.wsdl` (servicio: direcciones de pruebas y de producción) | `05919120708ff7650612fa6683c9336eaf919335d9a4db10e86759190af48602` |
| `xmldsig-core-schema.xsd` (firma XML del W3C, que importa `SuministroInformacion.xsd`) | `d102ad3df7664c307e0c2c776ba4a90513b1969974d8a940bae1a77f9f21e15d` |

`catalogo.xml` (de Factora) hace que `xmllint` encuentre en local el esquema de firmas del W3C,
que la AEAT importa por URL:

```sh
XML_CATALOG_FILES=crates/factora-core/esquemas/aeat/catalogo.xml \
  xmllint --noout --schema crates/factora-core/esquemas/aeat/SuministroLR.xsd envio.xml
```
