// Plantilla genérica de listados y estadísticas: recibe `sys.inputs.datos` con
// `empresa`, `titulo`, `subtitulo`, `columnas` ({titulo, numerica}), `filas` y `totales`.

#let d = sys.inputs.datos
#let acento = rgb("#0F766E")
#let suave = rgb("#5F6662")
#let borde = rgb("#E4E4E0")
#let apaisado = d.columnas.len() > 6

#set document(title: d.titulo)
#set text(font: "Inter", size: 8.5pt, lang: "es")
#set page(
  paper: "a4",
  flipped: apaisado,
  margin: (x: 14mm, top: 14mm, bottom: 18mm),
  header: context if counter(page).get().first() > 1 [
    #set text(size: 7.5pt, fill: suave)
    #d.empresa · #d.titulo
  ],
  footer: context [
    #set text(size: 7.5pt, fill: suave)
    #d.empresa #h(1fr) Página #counter(page).display("1 de 1", both: true)
  ],
)

#text(size: 14pt, weight: "bold", fill: acento, d.titulo) \
#text(fill: suave)[#d.empresa · #d.subtitulo]
#v(8pt)

#table(
  columns: d.columnas.map(c => if c.numerica { auto } else { 1fr }),
  stroke: (x, y) => if y == 0 { (bottom: acento + 0.8pt) } else { (bottom: borde + 0.4pt) },
  inset: (x: 4pt, y: 4pt),
  align: (x, y) => if d.columnas.at(x).numerica { right } else { left },
  table.header(..d.columnas.map(c => text(weight: "semibold", fill: suave, size: 7.5pt, c.titulo))),
  ..d.filas.flatten(),
  ..if d.totales != none { d.totales.map(t => text(weight: "bold", t)) } else { () },
)
