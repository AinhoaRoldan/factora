// Declaración responsable del sistema informático de facturación (art. 15 de la Orden
// HAC/1177/2024). Recibe `sys.inputs.datos` con los campos de `Declaracion`: el título, los
// apartados 1.a a 1.l, el anexo y, si es un borrador, qué falta y qué requisitos están pendientes.

#let d = sys.inputs.datos
#let acento = rgb("#0F766E")
#let suave = rgb("#5F6662")
#let aviso = rgb("#B42318")

#set document(title: d.titulo)
#set text(font: "Inter", size: 9.5pt, lang: "es")
#set par(leading: 0.6em, justify: false)
#set page(paper: "a4", margin: (x: 22mm, y: 20mm), footer: context [
  #set text(size: 7.5pt, fill: suave)
  #align(center)[Factora #d.apartados.at(2).valor · #counter(page).display() / #counter(page).final().first()]
])

#if d.datos_pendientes.len() > 0 or d.requisitos_pendientes.len() > 0 [
  #block(width: 100%, stroke: aviso + 0.8pt, radius: 2pt, inset: 8pt, fill: rgb("#FDECEA"))[
    #text(weight: "bold", fill: aviso)[BORRADOR: no firmar ni publicar hasta que esté completa y sin requisitos pendientes.]
    #if d.datos_pendientes.len() > 0 [
      \ #text(size: 8.5pt)[Datos por completar: #d.datos_pendientes.join("; ").]
    ]
    #if d.requisitos_pendientes.len() > 0 [
      #v(2pt)
      #text(size: 8.5pt)[Requisitos que el programa aún no cumple:]
      #for r in d.requisitos_pendientes [
        \ #text(size: 8.5pt)[– #r]
      ]
    ]
  ]
  #v(8pt)
]

#align(center, text(size: 13pt, weight: "bold", fill: acento, d.titulo))
#v(8pt)

#let apartado(a) = block(breakable: false, below: 9pt)[
  #text(weight: "semibold")[#a.clave) #a.rotulo] \
  #pad(left: 8pt)[#a.valor.split("\n").join(linebreak())]
]

#for a in d.apartados { apartado(a) }

#pagebreak(weak: true)
#align(center, text(size: 12pt, weight: "bold", fill: acento)[ANEXO])
#v(6pt)
#for a in d.anexo { apartado(a) }
