// Plantilla de recibos de cobro: tres recibos por hoja A4, separados por líneas de corte.
// Recibe `sys.inputs.datos` con los campos de `RecibosImprimibles` (empresa, expedicion y
// recibos); los importes ya vienen formateados en español.

#let d = sys.inputs.datos
#let acento = rgb("#0F766E")
#let suave = rgb("#5F6662")
#let borde = rgb("#C9CCC8")

#set document(title: "Recibos")
#set text(font: "Inter", size: 8.5pt, lang: "es")
#set par(leading: 0.5em)
#set page(paper: "a4", margin: (x: 12mm, y: 10mm))

#let campo(etiqueta, valor) = [
  #text(size: 6.5pt, weight: "semibold", fill: suave, upper(etiqueta)) \
  #valor
]

#let lineas(..partes) = partes.pos().filter(p => p != "").join(linebreak())

#let recibo(r) = block(width: 100%, height: 85mm, breakable: false, spacing: 0pt,
  rect(width: 100%, height: 100%, stroke: borde + 0.6pt, radius: 2pt, inset: (x: 6mm, y: 5mm))[
    #grid(columns: (1fr, auto), align: (left + horizon, right + horizon),
      [#text(size: 13pt, weight: "bold", fill: acento, "RECIBO") #h(6pt) #text(size: 10pt, weight: "semibold")[Nº #r.numero]],
      rect(stroke: acento + 0.8pt, radius: 2pt, inset: (x: 8pt, y: 5pt), text(size: 14pt, weight: "bold", r.importe)),
    )
    #v(3mm)
    #grid(columns: (1.3fr, 1fr, 1.3fr), gutter: 4mm,
      campo("Lugar y fecha de expedición", d.expedicion),
      campo("Vencimiento", text(weight: "bold", r.vencimiento)),
      campo("Documento", [#r.documento de #r.fecha_documento]),
    )
    #v(3mm)
    #campo("Importe en letra", text(style: "italic", r.importe_letra))
    #v(3mm)
    #grid(columns: (1fr, 1fr), gutter: 6mm,
      campo("Librado (paga)", [#text(weight: "semibold", r.cliente.nombre) \ #lineas(if r.cliente.nif != "" { "NIF " + r.cliente.nif } else { "" }, r.cliente.direccion, r.cliente.poblacion)]),
      campo("Librador (cobra)", [#text(weight: "semibold", d.empresa.nombre) \ #lineas("NIF " + d.empresa.nif, d.empresa.direccion, d.empresa.poblacion)]),
    )
    #v(1fr)
    #grid(columns: (1fr, 1fr), gutter: 6mm,
      campo("Concepto", r.concepto),
      campo("Domiciliación", if r.iban != "" { r.iban } else { "—" }),
    )
  ],
)

#let corte = block(height: 9.5mm, width: 100%, spacing: 0pt, align(horizon, line(length: 100%, stroke: (paint: borde, thickness: 0.5pt, dash: "dashed"))))

#for (i, r) in d.recibos.enumerate() {
  if i > 0 and calc.rem(i, 3) == 0 { pagebreak() } else if i > 0 { corte }
  recibo(r)
}
