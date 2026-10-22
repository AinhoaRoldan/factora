// Tutorial de Configuración (F1). Las opciones se guardan sobre la empresa real, así que el
// tutorial solo resalta y explica: no marca casillas, no escribe y no pulsa ningún botón. El
// aviso de albaranes se enseña con datos de ejemplo.

import { avisoAlbaranes } from "../albaranes/aviso.svelte";
import { campo, marca, type DefinicionTutorial } from "../tutorial/tutorial.svelte";

const sinEjemplo = () => avisoAlbaranes.cerrarEjemplo();

export const tutorialConfiguracion: DefinicionTutorial = {
  titulo: "Configuración",
  alSalir: sinEjemplo,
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
        "Indica si quieres que, al registrar un gasto o marcar un pedido como recibido, el precio de compra de cada artículo pase a ser el de esa compra: el precio de la línea con su descuento y sin IVA. Las tarifas que tienen margen se recalculan solas, igual que en la ficha del artículo. Útil si tus precios de coste cambian a menudo.",
    },
    {
      elemento: campo("config-concatenar"),
      titulo: "Concatenar comentarios al imprimir",
      texto:
        "En un documento puedes poner líneas de comentario (texto sin precio). Indica si, al imprimir, prefieres que cada comentario se una a la línea que va detrás: por ejemplo, «Obra calle Mayor:» seguido de «Tornillos» sale como un solo renglón «Obra calle Mayor: Tornillos», con el precio de los tornillos. Sin marcar, cada comentario sale en su propio renglón.",
    },
    {
      elemento: campo("config-descuento"),
      titulo: "Descuento habitual del cliente",
      texto:
        "Si un cliente tiene un descuento fijo, aquí eliges dónde prefieres aplicarlo: una sola vez sobre el total del documento (descuento general) o en cada línea por separado (salvo en los artículos marcados «Siempre sin descuento» o con descuento propio). El descuento de cada cliente se pone en su ficha.",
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
        "En mostrador sueles cobrar precios con el IVA dentro (5,00 € justos). Al separar base e IVA a veces sale un céntimo de más o de menos. Con la casilla marcada (viene así), el IVA se calcula como total menos base, para que el total sea exactamente el que cobraste. Sin marcar, el IVA es la base por el tipo, y el tique puede quedar un céntimo por debajo o por encima.",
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
        "Una factura a plazos guarda cada pago. Indica si quieres que, al cobrar el último (a mano, desde Bancos o en una remesa), se borre ese historial; la factura sigue cobrada. No se recomienda: perderías el registro de cuándo te pagaron cada parte, y ya no podrías deshacer el cobro ni la remesa de esos recibos.",
    },
    {
      elemento: campo("config-aviso-albaranes"),
      titulo: "Avisar de albaranes sin facturar",
      texto:
        "Un albarán es la nota de entrega; luego hay que convertirlo en factura. Si el cliente es una empresa o un profesional, la factura de lo entregado en un mes debe hacerse antes del día 16 del mes siguiente. Indica si quieres que, al abrir la empresa, te avise de los albaranes sin facturar a los que les queda poco para ese límite o que ya lo han pasado.",
    },
    {
      elemento: campo("config-dias_aviso_albaranes"),
      titulo: "Días de antelación",
      texto:
        "Con cuántos días de margen quieres el aviso, de 0 a 31: con 5, un albarán de octubre empieza a avisarte el 10 de noviembre. Solo se puede escribir si la casilla de al lado está marcada.",
      antes: sinEjemplo,
    },
    {
      elemento: marca("aviso-albaranes-lista"),
      titulo: "Así es el aviso",
      texto:
        "Esto es un ejemplo con datos inventados. Cada albarán sale con su cliente, su importe y el último día para facturarlo; en rojo, los que ya han pasado el plazo. Desde «Ver albaranes» vas a la lista para facturarlos.",
      antes: () => avisoAlbaranes.mostrarEjemplo(),
    },
    {
      elemento: campo("config-sufijo_recibos"),
      titulo: "Sufijo de recibos bancarios",
      texto:
        "Tres letras o números que forman parte de tu identificador de acreedor SEPA (en «ES70000…», el «000»). Es el que llevan los ficheros de remesas que envías al banco, aunque en los datos de la empresa hayas escrito otro. Viene «000». Déjalo así salvo que tu banco te pida otro.",
      antes: sinEjemplo,
    },
    {
      elemento: marca("config-impresion"),
      titulo: "Impresión",
      texto: "Textos que pueden salir en los documentos impresos.",
    },
    {
      elemento: campo("config-texto_copia"),
      titulo: "Texto de COPIA",
      texto:
        "La primera vez que imprimes varios ejemplares, el primero sale como ORIGINAL y los demás con esta palabra, para no confundirlos con el original. Por omisión, «COPIA»; puedes poner «Copia para el cliente» o lo que prefieras.",
    },
    {
      elemento: campo("config-texto_duplicado"),
      titulo: "Texto de DUPLICADO",
      texto:
        "El que sale cuando vuelves a imprimir (o envías por correo) un documento que ya se había impreso, por ejemplo si el cliente perdió la factura. Por omisión, «DUPLICADO».",
    },
    {
      elemento: campo("config-conceptos_bancarios"),
      titulo: "Conceptos bancarios",
      texto:
        "Frases que se te sugieren al apuntar un movimiento en Bancos («Transferencia», «Comisiones», «Ingreso efectivo»…). Escribe una por línea, de hasta 36 letras. Al apuntar también puedes escribir cualquier otra; las repetidas y las líneas vacías se quitan al guardar.",
    },
    {
      elemento: marca("config-copiar"),
      titulo: "Copiar a otras empresas",
      texto:
        "Para no repetir el mismo cambio en cada empresa (una gestoría puede tener cientos): copia parte de la configuración de esta empresa a las que elijas. Se copia lo guardado, así que guarda antes tus cambios.",
    },
    {
      elemento: marca("config-copiar-boton"),
      titulo: "Copiar a otras empresas…",
      texto:
        "Abre una ventana donde eliges qué copiar (tipos de IVA, epígrafes, formas de pago, familias, rutas, conceptos bancarios, opciones de funcionamiento y textos) y a qué empresas, con buscador. Antes de tocar nada te enseña qué cambiaría en cada empresa, y solo copia si confirmas. Las listas solo reciben lo que les falta: no se pisa lo que ya tienen. Dentro de esa ventana, F1 explica cada parte. No la abrimos: es solo una demostración.",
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

/** Ventana «Copiar la configuración a otras empresas». Solo explica: no simula ni copia nada. */
export const tutorialCopiarConfiguracion: DefinicionTutorial = {
  titulo: "Copiar la configuración",
  pasos: [
    {
      elemento: marca("copiar-config-elementos"),
      titulo: "Qué copiar",
      texto:
        "Marca lo que quieres llevar a las otras empresas. Tipos de IVA, epígrafes, formas de pago, familias, rutas y conceptos bancarios: solo se añade lo que a la otra empresa le falta. Opciones de funcionamiento y textos de COPIA y DUPLICADO: se igualan a los de esta empresa. No se copian los datos propios de cada empresa (NIF, dirección, IBAN…), el certificado ni el envío automático a la AEAT. Las series no se copian porque no son un ajuste: existen en cuanto se graba un documento en ellas.",
    },
    {
      elemento: marca("copiar-config-formas"),
      titulo: "Formas de pago que ya existen",
      texto: "Sin marcar, una forma de pago que la otra empresa ya tiene (mismo nombre) no se toca. Marcada, se le ponen los vencimientos de esta empresa.",
    },
    {
      elemento: marca("elegir-empresas-buscar"),
      titulo: "Buscar empresas",
      texto: "Escribe parte del nombre, el código o el NIF para filtrar la lista. Lo que ya habías marcado se conserva al cambiar de filtro.",
    },
    {
      elemento: marca("elegir-empresas-lista"),
      titulo: "Elegir las empresas",
      texto: "Clic o Espacio marcan y desmarcan la empresa del cursor; ↑ y ↓ mueven el cursor. La empresa de origen no aparece.",
    },
    {
      elemento: marca("elegir-empresas-acciones"),
      titulo: "Elegir las que se ven",
      texto: "Marca de golpe todas las empresas que cumplen el filtro, o quita las que se ven.",
    },
    {
      elemento: marca("copiar-config-simular"),
      titulo: "Ver qué cambiaría",
      texto: "Comprueba cada empresa sin cambiar nada y lista lo que se añadiría o igualaría. Hay que pasar por aquí antes de copiar.",
    },
    {
      elemento: marca("copiar-config-copiar"),
      titulo: "Copiar",
      texto:
        "Solo se activa después de ver qué cambiaría y si no has cambiado nada desde entonces. Pide una confirmación aparte. No lo pulsamos: es solo una demostración.",
    },
    {
      elemento: marca("copiar-config-informe"),
      titulo: "El informe",
      texto: "Una fila por empresa: copiada, ya la tenía (sin cambios) o error, con el detalle de lo que cambió. Un error en una empresa no detiene a las demás.",
    },
  ],
};
