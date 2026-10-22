// Tutorial de Clientes (F1). La lista explica cada botón, abre un cliente nuevo de ejemplo y
// recorre todos los campos escribiendo datos de muestra; al final cancela, así que no se guarda nada.

import {
  abrirEditorNuevo as abrirNuevo,
  campo,
  cerrarEditor,
  EDITOR,
  editorAbierto,
  marca,
  type DefinicionTutorial,
  type Paso,
} from "../tutorial/tutorial.svelte";

/** Pasos del formulario. Los datos de ejemplo solo se escriben desde el tutorial completo. */
const PASOS_EDITOR: Paso[] = [
  {
    elemento: EDITOR,
    titulo: "La ficha del cliente",
    texto:
      "Aquí se rellenan los datos del cliente, ordenados por apartados.\n\nIntro salta al campo siguiente, Ctrl+Intro guarda y Esc cancela. Vamos a rellenar uno de ejemplo, que no se guardará.",
  },
  {
    elemento: campo("cliente-codigo"),
    titulo: "Código",
    texto: "Factora propone el siguiente número libre. Puedes cambiarlo por el que quieras, pero no puede repetirse entre clientes.",
  },
  {
    elemento: campo("cliente-nombre"),
    titulo: "Nombre",
    texto: "El nombre con el que conoces al cliente y con el que lo buscarás. Junto con el código, es lo único obligatorio.",
    escribir: "Ferretería López",
  },
  {
    elemento: campo("cliente-nombre_fiscal"),
    titulo: "Nombre fiscal",
    texto: "La razón social que debe salir en las facturas, tal como figura en su NIF. Si lo dejas vacío, se usa el nombre.",
    escribir: "Ferretería López Hermanos, S.L.",
  },
  {
    elemento: campo("cliente-nif"),
    titulo: "NIF",
    texto: "El NIF o CIF del cliente. Si es de España, Factora comprueba que la letra o cifra de control sea correcta.\n\nEs necesario para hacerle facturas completas; para tiques no hace falta.",
    escribir: "B09123456",
  },
  {
    elemento: campo("cliente-pais"),
    titulo: "País",
    texto: "Código de dos letras del país: ES para España, PT para Portugal, FR para Francia… Si lo dejas vacío se entiende que es España.",
  },
  {
    elemento: campo("cliente-direccion"),
    titulo: "Dirección",
    texto: "Calle y número. Sale en las facturas y en las etiquetas de correo.",
    escribir: "Calle Mayor, 3",
  },
  {
    elemento: campo("cliente-codigo_postal"),
    titulo: "Código postal",
    texto: "En España debe tener 5 cifras. También sirve para filtrar el listado de clientes por zona.",
    escribir: "09400",
  },
  {
    elemento: campo("cliente-poblacion"),
    titulo: "Población",
    texto: "La localidad del cliente.",
    escribir: "Aranda de Duero",
  },
  {
    elemento: campo("cliente-provincia"),
    titulo: "Provincia",
    texto: "La provincia. Hacienda la pide en algunas declaraciones, como el modelo 347.",
    escribir: "Burgos",
  },
  {
    elemento: campo("cliente-telefono"),
    titulo: "Teléfono",
    texto: "Para tenerlo a mano; aparece en la lista de clientes.",
    escribir: "947 50 12 34",
  },
  {
    elemento: campo("cliente-email"),
    titulo: "Correo electrónico",
    texto: "A esta dirección se envían las facturas y presupuestos cuando los mandas por correo desde Factora.",
    escribir: "pedidos@ferreterialopez.es",
  },
  {
    elemento: campo("cliente-tarifa"),
    titulo: "Tarifa",
    texto: "Cada artículo puede tener hasta 3 precios de venta. Aquí eliges cuál se aplica a este cliente: por ejemplo, la 1 para el público y la 2 para profesionales.",
  },
  {
    elemento: campo("cliente-descuento"),
    titulo: "Descuento habitual",
    texto: "El descuento que le haces siempre a este cliente. Al hacerle un documento se aplica solo: en el descuento general o en cada línea, según elijas en Configuración. Si va a las líneas, no se aplica a los artículos marcados «Siempre sin descuento» ni a los que ya tienen descuento propio.",
    escribir: "5",
  },
  {
    elemento: campo("cliente-recargo_equivalencia"),
    titulo: "Recargo de equivalencia",
    texto: "Márcalo si el cliente es un pequeño comercio que revende lo que te compra y tributa en este régimen. Sus facturas sumarán el recargo además del IVA.",
  },
  {
    elemento: campo("cliente-retiene"),
    titulo: "Retiene IRPF",
    texto: "Márcalo si este cliente te aplica retención de IRPF al pagarte (lo normal si eres profesional y le facturas a una empresa). Las facturas restarán la retención.",
  },
  {
    elemento: campo("cliente-exento_iva"),
    titulo: "Exento de IVA",
    texto: "Para clientes a los que se factura sin IVA, como algunas ventas a otros países. Si no estás seguro, déjalo sin marcar y consulta con tu asesor.",
  },
  {
    elemento: campo("cliente-agente_id"),
    titulo: "Agente",
    texto: "El comercial que lleva a este cliente. Sus ventas cuentan en la liquidación de comisiones de ese agente.\n\nEn esta y en el resto de listas desplegables puedes escribir para ir a una opción: «Ma» salta a la primera que empieza por «Ma». Si la lista tiene más de 15 opciones, lo que escribas la filtra (Retroceso borra y Esc quita el filtro).",
  },
  {
    elemento: campo("cliente-comision"),
    titulo: "Comisión",
    texto: "El porcentaje que gana el agente con este cliente. Al elegir agente se propone el suyo, pero puedes cambiarlo.",
  },
  {
    elemento: campo("cliente-ruta"),
    titulo: "Ruta",
    texto: "Agrupa clientes por zona o recorrido. Sirve para filtrar listados y para asignar agentes a toda una ruta de una vez. Las rutas se crean en Listas.",
  },
  {
    elemento: campo("cliente-iban"),
    titulo: "IBAN",
    texto: "La cuenta bancaria del cliente. Solo hace falta si le cobras con recibos domiciliados (remesas SEPA).",
    escribir: "ES9121000418450200051332",
  },
  {
    elemento: campo("cliente-bic"),
    titulo: "BIC",
    texto: "El código internacional de su banco. Es opcional para cuentas españolas.",
    escribir: "CAIXESBBXXX",
  },
  {
    elemento: campo("cliente-mandato_referencia"),
    titulo: "Referencia del mandato",
    texto: "Para domiciliar recibos, el cliente debe firmarte una autorización llamada mandato SEPA. Aquí va su referencia, que la eliges tú.",
    escribir: "MANDATO-0001",
  },
  {
    elemento: campo("cliente-mandato_fecha"),
    titulo: "Fecha de firma",
    texto: "El día en que el cliente firmó el mandato. Sin referencia y fecha, sus recibos no pueden ir en una remesa.",
  },
  {
    elemento: campo("cliente-notas"),
    titulo: "Observaciones internas",
    texto: "Notas solo para ti: horarios de entrega, a quién preguntar… No salen en ningún documento.",
    escribir: "Entregar por la mañana.",
  },
  {
    elemento: `${EDITOR} button[type="submit"]`,
    titulo: "Guardar",
    texto: "Guarda la ficha (también con Ctrl+Intro). Si algo no está bien, el campo se marca en rojo y te dice qué falla.",
  },
];

/** Tutorial del editor abierto por el usuario: solo explica, no escribe en su ficha. */
export const tutorialEditorCliente: DefinicionTutorial = {
  titulo: "Ficha de cliente",
  pasos: PASOS_EDITOR.map(({ escribir: _, ...paso }) => paso),
};

export const tutorialClientes: DefinicionTutorial = {
  titulo: "Clientes",
  alSalir: () => (editorAbierto() ? cerrarEditor() : undefined),
  pasos: [
    {
      titulo: "Bienvenido a Clientes",
      texto: "Aquí guardas las fichas de las personas y empresas a las que vendes. Cuando hagas un presupuesto o una factura, sus datos se rellenarán solos.\n\nTe enseño cada parte. Usa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: marca("lista"),
      antes: cerrarEditor,
      titulo: "La lista de clientes",
      texto: "Todos tus clientes con sus datos principales. Muévete con ↑ y ↓; con Intro o doble clic abres la ficha del seleccionado.",
    },
    {
      elemento: marca("buscar"),
      antes: cerrarEditor,
      titulo: "Buscar",
      texto: "Escribe parte del código, del nombre o del NIF y la lista se filtra al momento. Para llegar aquí rápido pulsa / o Ctrl+F; Esc borra la búsqueda.",
    },
    {
      elemento: marca("recuento"),
      antes: cerrarEditor,
      titulo: "Recuento",
      texto: "Cuántos clientes hay en la lista (o cuántos coinciden con la búsqueda).",
    },
    {
      elemento: "#menu-editar-clientes",
      antes: cerrarEditor,
      titulo: "Editar en bloque",
      texto: "Cambios que afectan a muchos clientes a la vez, como asignar un agente a todos los de una ruta. Atajo: Alt+E.",
    },
    {
      elemento: marca("editar"),
      antes: cerrarEditor,
      titulo: "Editar",
      texto: "Abre la ficha del cliente seleccionado para cambiar sus datos. Atajo: Intro.",
    },
    {
      elemento: marca("borrar"),
      antes: cerrarEditor,
      titulo: "Borrar",
      texto: "Elimina el cliente seleccionado tras pedirte confirmación. Las facturas que ya le hiciste conservan sus datos. Atajo: Supr.",
    },
    {
      elemento: marca("nuevo"),
      antes: cerrarEditor,
      clic: true,
      titulo: "Nuevo cliente",
      texto: "Da de alta un cliente. Atajo: Ins.\n\nPulsa «Hazlo por mí» y lo abro yo para enseñarte la ficha.",
    },
    ...PASOS_EDITOR.map((paso) => ({ ...paso, antes: abrirNuevo })),
    {
      elemento: `${EDITOR} footer button[type="button"]`,
      antes: abrirNuevo,
      clic: true,
      titulo: "Cancelar",
      texto: "Cierra la ficha sin guardar (también con Esc). Como era un ejemplo, la cancelamos.",
    },
    {
      elemento: marca("atajos"),
      antes: cerrarEditor,
      titulo: "Atajos de teclado",
      texto: "Abajo tienes siempre las teclas de la pantalla en la que estás. Con F1 vuelves a ver este tutorial cuando quieras.",
    },
    {
      titulo: "¡Listo!",
      texto: "Ya sabes manejar los clientes. Cada pantalla tiene su propio tutorial: pulsa F1 en cualquiera de ellas.",
    },
  ],
};
