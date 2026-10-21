// Plantilla de etiquetas sobre hojas A4: rejilla de `hoja.filas` × `hoja.columnas` etiquetas de
// `hoja.ancho` × `hoja.alto` mm. Recibe `sys.inputs.datos` con los campos de
// `EtiquetasImprimibles`: `tipo` ("correspondencia" o "articulos"), `hoja` y `hojas` (cada hoja,
// una lista de huecos; `none` = hueco vacío).

#let d = sys.inputs.datos
#let h = d.hoja
#let suave = rgb("#5F6662")

#set document(title: "Etiquetas")
#set text(font: "Inter", size: calc.min(9.5, h.alto * 0.24) * 1pt, lang: "es")
#set par(leading: 0.45em)
#set page(paper: "a4", margin: (top: h.margen_superior * 1mm, left: h.margen_izquierdo * 1mm, right: 0mm, bottom: 0mm))

#let correspondencia(e) = block(width: 100%, height: 100%, inset: (x: 5mm, y: 3mm), clip: true,
  align(horizon, e.lineas.enumerate().map(((i, l)) => if i == 0 { text(weight: "semibold", l) } else { l }).join(linebreak())),
)

#let articulo(e) = block(width: 100%, height: 100%, inset: (x: 2.5mm, y: 2mm), clip: true)[
  #text(weight: "semibold", e.lineas.at(0))
  #if e.variante != none [ \ #text(size: 0.9em, e.variante)]
  #v(1fr)
  #grid(columns: (1fr, auto), align: (left + bottom, right + bottom),
    text(size: 0.8em, fill: suave, e.codigo),
    text(size: 1.5em, weight: "bold", e.precio),
  )
  #if e.barras_svg != none {
    v(1mm)
    align(center, image(bytes(e.barras_svg), format: "svg", width: e.barras_ancho * 1mm))
  }
]

#for (n, hoja) in d.hojas.enumerate() {
  if n > 0 { pagebreak() }
  grid(
    columns: (h.ancho * 1mm,) * h.columnas,
    rows: (h.alto * 1mm,) * h.filas,
    column-gutter: h.separacion_horizontal * 1mm,
    row-gutter: h.separacion_vertical * 1mm,
    ..hoja.map(e => if e == none { [] } else if d.tipo == "articulos" { articulo(e) } else { correspondencia(e) }),
  )
}
