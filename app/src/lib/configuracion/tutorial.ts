// Tutorial de Configuración (F1). Las opciones se guardan sobre la empresa real, así que el
// tutorial solo resalta y explica: no marca casillas, no escribe y no pulsa ningún botón.

import { campo, marca, type DefinicionTutorial } from "../tutorial/tutorial.svelte";

export const tutorialConfiguracion: DefinicionTutorial = {
  titulo: "Configuración",
  pasos: [
    {
      titulo: "Configuración",
      texto:
        "Aquí ajustas cómo quieres que funcione la empresa abierta. Cada empresa tiene su propia configuración, y si no tocas nada se usan valores pensados para la mayoría.\n\nTe explico cada opción sin cambiar ninguna. Usa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: marca("config-documentos"),
      titulo: "Documentos",
      texto: "Preferencias para presupuestos, albaranes y facturas. Las vemos una a una.",
    },
    {
      elemento: campo("config-resumir"),
      titulo: "Resumir artículos repetidos",
      texto:
        "Indica qué prefieres cuando añades a un documento un artículo que ya está en él: con la casilla marcada, sumar la cantidad a la línea que ya había (3 + 2 tornillos = una línea de 5); sin marcar, poner una línea nueva.",
    },
    {
      elemento: campo("config-existencias"),
      titulo: "Avisar de existencias insuficientes",
      texto: "Indica si quieres un aviso al vender más unidades de las que tienes en el almacén. Es solo un aviso: la venta se puede hacer igualmente.",
    },
    {
      elemento: campo("config-precio-compra"),
      titulo: "Actualizar el precio de compra",
      texto:
        "Indica si quieres que, al registrar un gasto o recibir un pedido, el precio de compra del artículo pase a ser el de esa compra. Útil si tus precios de coste cambian a menudo.",
    },
    {
      elemento: campo("config-concatenar"),
      titulo: "Concatenar comentarios al imprimir",
      texto:
        "En un documento puedes poner líneas de comentario (texto sin precio). Indica si, al imprimir, prefieres que varias líneas de comentario seguidas se junten en un solo párrafo en lugar de salir cada una en su renglón.",
    },
    {
      elemento: campo("config-descuento"),
      titulo: "Descuento habitual del cliente",
      texto:
        "Si un cliente tiene un descuento fijo, aquí eliges dónde prefieres aplicarlo: una sola vez sobre el total del documento (descuento general) o en cada línea por separado.",
    },
    {
      elemento: marca("config-tiques"),
      titulo: "Ventas en mostrador",
      texto:
        "Un tique es una factura simplificada: la de las ventas rápidas de mostrador, sin datos del cliente. Hacienda solo la permite hasta cierto importe.",
    },
    {
      elemento: campo("config-limitar"),
      titulo: "Limitar el importe de los tiques",
      texto:
        "Con la casilla marcada, Factora no te deja guardar un tique que pase del importe máximo (tampoco una devolución): tendrás que hacer una factura completa con los datos del cliente. Viene marcada.",
    },
    {
      elemento: campo("config-limite_tique"),
      titulo: "Importe máximo",
      texto:
        "El tope de cada tique, con el IVA incluido. Por omisión, 400 €, el límite general. Algunos sectores, como la hostelería o el comercio minorista, pueden llegar a 3.000 €; si no sabes cuál es el tuyo, consúltalo con tu asesor.",
    },
    {
      elemento: campo("config-ajustar"),
      titulo: "Ajustar el IVA de los tiques",
      texto:
        "En mostrador sueles cobrar precios con el IVA dentro (5,00 € justos). Al separar base e IVA a veces sale un céntimo de más o de menos. Indica si prefieres que el IVA se calcule como total menos base, para que el total sea exactamente el que cobraste.",
    },
    {
      elemento: marca("config-cobros"),
      titulo: "Cobros y albaranes",
      texto: "Preferencias sobre los plazos de cobro y los albaranes pendientes de facturar.",
    },
    {
      elemento: campo("config-borrar-plazos"),
      titulo: "Borrar los plazos al cobrar el último",
      texto:
        "Una factura a plazos guarda cada pago. Indica si quieres que, al cobrar el último, se borre ese historial. No se recomienda: perderías el registro de cuándo te pagaron cada parte.",
    },
    {
      elemento: campo("config-aviso-albaranes"),
      titulo: "Avisar de albaranes sin facturar",
      texto:
        "Un albarán es la nota de entrega; luego hay que convertirlo en factura. Indica si quieres que, al abrir la empresa, te avise de los albaranes que llevan tiempo sin facturar para que no se te olviden.",
    },
    {
      elemento: campo("config-dias_aviso_albaranes"),
      titulo: "Días de antelación",
      texto: "Con cuántos días de margen quieres el aviso, de 0 a 31. Solo se puede escribir si la casilla de al lado está marcada.",
    },
    {
      elemento: campo("config-sufijo_recibos"),
      titulo: "Sufijo de recibos bancarios",
      texto:
        "Tres letras o números que identifican tu empresa en los ficheros de recibos que envías al banco. Viene «000». Déjalo así salvo que tu banco te pida otro.",
    },
    {
      elemento: marca("config-impresion"),
      titulo: "Impresión",
      texto: "Textos que pueden salir en los documentos impresos.",
    },
    {
      elemento: campo("config-texto_copia"),
      titulo: "Texto de COPIA",
      texto: "La palabra que marca un ejemplar como copia, para no confundirlo con el original. Por omisión, «COPIA»; puedes poner «Copia para el cliente» o lo que prefieras.",
    },
    {
      elemento: campo("config-texto_duplicado"),
      titulo: "Texto de DUPLICADO",
      texto: "Lo mismo para los duplicados (un segundo original, por ejemplo si el cliente perdió la factura). Por omisión, «DUPLICADO».",
    },
    {
      elemento: campo("config-conceptos_bancarios"),
      titulo: "Conceptos bancarios",
      texto:
        "Frases que se te sugieren al apuntar un movimiento en Bancos («Transferencia», «Comisiones», «Ingreso efectivo»…). Escribe una por línea, de hasta 36 letras. Al apuntar también puedes escribir cualquier otra; las repetidas y las líneas vacías se quitan al guardar.",
    },
    {
      elemento: marca("config-omision"),
      titulo: "Valores por omisión",
      texto:
        "Vuelve a dejar todas las opciones y los conceptos bancarios como venían de fábrica. Antes te pide confirmación, porque se pierde lo que hayas cambiado.",
    },
    {
      elemento: marca("config-descartar"),
      titulo: "Descartar",
      texto: "Deshace lo que hayas tocado desde la última vez que guardaste (también con Esc). Solo se activa cuando hay cambios; arriba verás «Cambios sin guardar».",
    },
    {
      elemento: marca("config-guardar"),
      titulo: "Guardar",
      texto: "Guarda la configuración (también con Ctrl+Intro). Si algún dato no vale, se marca en rojo y te dice por qué.",
    },
    {
      elemento: marca("atajos"),
      titulo: "Atajos de teclado",
      texto: "Abajo tienes las teclas de esta pantalla: Ctrl+Intro guarda, Esc descarta y F9 abre la calculadora. Con F1 vuelves a ver este tutorial.",
    },
    {
      titulo: "¡Listo!",
      texto: "Ya conoces la configuración. Cada pantalla tiene su propio tutorial: pulsa F1 en cualquiera de ellas.",
    },
  ],
};
