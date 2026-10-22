// Plantilla de documento comercial de Factora (factura, albarán, presupuesto, tique, pedido…).
// Recibe `sys.inputs.datos` con los campos de `DocumentoImprimible`; los importes ya vienen
// formateados en español. Se puede personalizar por empresa desde Factora.

#let d = sys.inputs.datos
#let acento = rgb("#0F766E")
#let suave = rgb("#5F6662")
#let borde = rgb("#E4E4E0")

#set document(title: d.titulo + " " + d.numero)
#set text(font: "Inter", size: 9pt, lang: "es")
#set par(leading: 0.55em)

#let cabecera_tabla(..celdas) = celdas.pos().map(c => text(weight: "semibold", fill: suave, size: 8pt, c))

#let cuerpo(ejemplar) = [
  #set page(
    paper: "a4",
    margin: (x: 16mm, top: 16mm, bottom: 22mm),
    footer: context [
      #set text(size: 7.5pt, fill: suave)
      #grid(columns: (1fr, auto, 1fr),
        [#d.empresa.nombre · NIF #d.empresa.nif],
        text(weight: "bold", fill: acento, ejemplar),
        align(right)[Página #counter(page).display("1 de 1", both: true)])
    ],
  )
  #counter(page).update(1)

  // QR tributario de Veri*factu (Orden HAC/1177/2024, arts. 20 y 21, y especificación de la AEAT):
  // al principio de la factura, centrado, entre 30 y 40 mm, con el texto «QR tributario:» encima y,
  // debajo, la frase «Factura verificable en la sede electrónica de la AEAT» (letra no menor que la
  // del resto de la factura). Va una sola vez, en la primera página.
  #if d.qr_svg != none [
    #align(center)[
      #text(size: 9pt, weight: "semibold")[QR tributario:] \
      #v(2pt)
      #image(bytes(d.qr_svg), format: "svg", width: 32mm) \
      #v(2pt)
      #text(size: 9pt, weight: "semibold")[Factura verificable en la sede electrónica de la AEAT]
    ]
    #v(6mm)
  ]

  // Cabecera: emisor y datos del documento.
  #grid(columns: (1fr, auto), gutter: 12pt,
    [
      #text(size: 14pt, weight: "bold", d.empresa.nombre) \
      NIF #d.empresa.nif \
      #if d.empresa.direccion != "" [#d.empresa.direccion \ ]
      #if d.empresa.poblacion != "" [#d.empresa.poblacion \ ]
      #if d.empresa.telefono != "" [Tel. #d.empresa.telefono \ ]
      #if d.empresa.email != "" [#d.empresa.email \ ]
      #if d.empresa.web != "" [#d.empresa.web]
    ],
    box(inset: 10pt, radius: 4pt, stroke: acento + 0.8pt, width: 62mm)[
      #text(size: 13pt, weight: "bold", fill: acento, d.titulo) \
      #v(2pt)
      #grid(columns: (auto, 1fr), column-gutter: 6pt, row-gutter: 4pt,
        text(fill: suave)[Número], text(weight: "semibold", d.numero),
        text(fill: suave)[Fecha], d.fecha,
        ..if d.fecha_operacion != none { (text(fill: suave)[Operación], d.fecha_operacion) } else { () })
    ],
  )

  #v(10pt)
  #box(width: 100%, inset: 9pt, radius: 4pt, fill: rgb("#F7F7F5"))[
    #text(size: 8pt, fill: suave)[CLIENTE] \
    #text(weight: "semibold", d.tercero.nombre) \
    #if d.tercero.nif != "" [NIF #d.tercero.nif \ ]
    #if d.tercero.direccion != "" [#d.tercero.direccion \ ]
    #if d.tercero.poblacion != "" [#d.tercero.poblacion]
  ]

  #if d.aviso != none [
    #v(6pt)
    #box(width: 100%, inset: 7pt, radius: 4pt, stroke: rgb("#B91C1C") + 0.6pt, text(fill: rgb("#B91C1C"), d.aviso))
  ]

  // Líneas. Talla y color van en columnas propias y el lote (con su caducidad) bajo la
  // descripción, solo si la empresa los usa y alguna línea los lleva.
  #v(10pt)
  #let con_dto = d.hay_descuentos
  #let variantes = (if d.hay_tallas { ("Talla",) } else { () }) + (if d.hay_colores { ("Color",) } else { () })
  #let titulos = ("Código", "Descripción") + variantes + ("Cant.", "Precio") + if con_dto { ("Dto.",) } else { () } + ("IVA", "Importe")
  #let columnas = titulos.enumerate().map(((i, _)) => if i == 1 { 1fr } else { auto })
  #let primera_cifra = 2 + variantes.len()
  #let descripcion(l) = if d.hay_lotes and (l.lote != "" or l.caducidad != "") [
    #l.descripcion \
    #text(size: 7.5pt, fill: suave)[#if l.lote != "" [Lote #l.lote]#if l.lote != "" and l.caducidad != "" [ · ]#if l.caducidad != "" [Cad. #l.caducidad]]
  ] else { l.descripcion }
  #table(
    columns: columnas,
    stroke: (x, y) => if y == 0 { (bottom: acento + 0.8pt) } else { (bottom: borde + 0.4pt) },
    inset: (x: 5pt, y: 5pt),
    align: (x, y) => if x >= primera_cifra { right } else { left },
    table.header(..cabecera_tabla(..titulos)),
    ..d.lineas.map(l => if l.comentario {
      (table.cell(colspan: columnas.len(), text(style: "italic", fill: suave, l.descripcion)),)
    } else {
      ((l.codigo, descripcion(l))
        + (if d.hay_tallas { (l.talla,) } else { () })
        + (if d.hay_colores { (l.color,) } else { () })
        + (l.cantidad, l.precio)
        + (if con_dto { (l.descuento,) } else { () })
        + (l.iva, l.importe))
    }).flatten(),
  )

  // Totales.
  #v(6pt)
  #grid(columns: (1fr,),
  align(right)[
    #table(
      columns: if d.hay_recargo { (auto, auto, auto, auto, auto) } else { (auto, auto, auto) },
      stroke: (x, y) => if y == 0 { (bottom: borde + 0.6pt) } else { none },
      inset: (x: 6pt, y: 4pt),
      align: right,
      ..cabecera_tabla(..("Base imponible", "IVA", "Cuota") + if d.hay_recargo { ("R.E.", "Cuota R.E.") } else { () }),
      ..d.grupos.map(g => (g.base, g.iva, g.cuota_iva) + if d.hay_recargo { (g.recargo, g.cuota_recargo) } else { () }).flatten(),
    )
    #if d.descuento_general != none [Descuento general aplicado: #d.descuento_general \ ]
    #if d.retencion != none [#d.retencion \ ]
    #v(2pt)
    #box(inset: (x: 10pt, y: 7pt), radius: 4pt, fill: acento)[
      #text(fill: white, weight: "bold", size: 12pt)[TOTAL #h(10pt) #d.total]
    ]
  ])

  // Forma de pago y vencimientos.
  #if d.forma_pago != none or d.plazos.len() > 0 [
    #v(8pt)
    #text(weight: "semibold")[Forma de pago:] #if d.forma_pago != none [#d.forma_pago]
    #if d.empresa.iban != "" [ · IBAN #d.empresa.iban]
    #if d.plazos.len() > 0 [
      #v(2pt)
      #table(columns: (auto, auto, auto), stroke: none, inset: (x: 5pt, y: 2pt), align: (left, right, left),
        ..cabecera_tabla("Vencimiento", "Importe", ""),
        ..d.plazos.map(p => (p.vencimiento, p.importe, if p.pagado [Pagado] else [])).flatten())
    ]
  ]

  #if d.notas != "" [
    #v(8pt)
    #text(fill: suave, d.notas)
  ]
]

#for (i, ejemplar) in d.ejemplares.enumerate() {
  if i > 0 { pagebreak() }
  cuerpo(ejemplar)
}
