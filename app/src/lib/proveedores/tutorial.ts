// Tutorial de Proveedores (F1). Explica la lista, abre un proveedor nuevo de ejemplo y recorre la
// ficha escribiendo datos de muestra; al final cancela, así que no se guarda nada.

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

/** Pasos de la ficha. Los datos de ejemplo solo se escriben desde el tutorial completo. */
const PASOS_EDITOR: Paso[] = [
  {
    elemento: EDITOR,
    titulo: "La ficha del proveedor",
    texto:
      "Aquí guardas los datos de quien te vende: con ellos se rellenan solos tus gastos y pedidos.\n\nIntro salta al campo siguiente, Ctrl+Intro guarda y Esc cancela. Vamos a rellenar uno de ejemplo, que no se guardará.",
  },
  {
    elemento: campo("proveedor-codigo"),
    titulo: "Código",
    texto: "Factora propone el siguiente número libre. Puedes cambiarlo, pero no puede repetirse entre proveedores.",
  },
  {
    elemento: campo("proveedor-nombre"),
    titulo: "Nombre",
    texto: "El nombre con el que conoces al proveedor y con el que lo buscarás. Junto con el código, es lo único obligatorio.",
    escribir: "Almacenes Duero",
  },
  {
    elemento: campo("proveedor-nombre_fiscal"),
    titulo: "Nombre fiscal",
    texto: "La razón social que figura en sus facturas. Si lo dejas vacío, se usa el nombre.",
    escribir: "Almacenes Duero, S.A.",
  },
  {
    elemento: campo("proveedor-nif"),
    titulo: "NIF",
    texto: "El NIF o CIF del proveedor, tal como viene en sus facturas. Lo necesitas para el libro de facturas recibidas y para el modelo 347.",
    escribir: "B09123456",
  },
  {
    elemento: campo("proveedor-pais"),
    titulo: "País",
    texto: "Código de dos letras del país: ES para España, PT para Portugal… Si lo dejas vacío se entiende que es España.",
  },
  {
    elemento: campo("proveedor-direccion"),
    titulo: "Dirección",
    texto: "Calle y número del proveedor.",
    escribir: "Polígono Allendeduero, nave 7",
  },
  {
    elemento: campo("proveedor-codigo_postal"),
    titulo: "Código postal",
    texto: "En España, 5 cifras.",
    escribir: "09400",
  },
  {
    elemento: campo("proveedor-poblacion"),
    titulo: "Población",
    texto: "La localidad del proveedor.",
    escribir: "Aranda de Duero",
  },
  {
    elemento: campo("proveedor-provincia"),
    titulo: "Provincia",
    texto: "La provincia. Hacienda la pide en el modelo 347.",
    escribir: "Burgos",
  },
  {
    elemento: campo("proveedor-contacto"),
    titulo: "Persona de contacto",
    texto: "A quién llamas cuando necesitas algo: el comercial o la persona de pedidos.",
    escribir: "Marta (pedidos)",
  },
  {
    elemento: campo("proveedor-telefono"),
    titulo: "Teléfono",
    texto: "Para tenerlo a mano; aparece en la lista de proveedores.",
    escribir: "947 50 98 76",
  },
  {
    elemento: campo("proveedor-email"),
    titulo: "Correo electrónico",
    texto: "Su dirección de correo, por ejemplo para mandarle los pedidos.",
    escribir: "pedidos@almacenesduero.es",
  },
  {
    elemento: campo("proveedor-web"),
    titulo: "Sitio web",
    texto: "Su página web o tienda en línea, si la tiene.",
    escribir: "almacenesduero.es",
  },
  {
    elemento: campo("proveedor-iban"),
    titulo: "IBAN",
    texto: "La cuenta del proveedor, para tenerla a mano cuando le pagues por transferencia. Se comprueba que los dígitos de control sean correctos.",
    escribir: "ES9121000418450200051332",
  },
  {
    elemento: campo("proveedor-bic"),
    titulo: "BIC",
    texto: "El código internacional de su banco. Es opcional para cuentas españolas.",
  },
  {
    elemento: campo("proveedor-epigrafe"),
    titulo: "Epígrafe de gasto habitual",
    texto: "El tipo de gasto que suele ser este proveedor: compras de mercadería, suministros, alquiler… Te sirve de referencia al clasificar sus gastos, porque el epígrafe de cada gasto se elige en el propio gasto. Los epígrafes se definen en los datos de la empresa.",
  },
  {
    elemento: campo("proveedor-retencion"),
    titulo: "Retención IRPF",
    texto: "Si es un profesional (asesor, abogado…) o te alquila el local, al pagarle le retienes IRPF y luego lo ingresas a Hacienda (modelos 111 y 115). Pon aquí el porcentaje y se propondrá en sus facturas.",
  },
  {
    elemento: campo("proveedor-exento_iva"),
    titulo: "Factura sin IVA",
    texto: "Para proveedores cuyas facturas no llevan IVA, como algunas compras en el extranjero. Si no estás seguro, déjalo sin marcar y consulta con tu asesor.",
  },
  {
    elemento: campo("proveedor-notas"),
    titulo: "Observaciones internas",
    texto: "Notas solo para ti: días de reparto, pedido mínimo, condiciones pactadas…",
    escribir: "Reparte martes y jueves. Pedido mínimo 150 €.",
  },
  {
    elemento: `${EDITOR} button[type="submit"]`,
    titulo: "Guardar",
    texto: "Guarda la ficha (también con Ctrl+Intro). Si algo no está bien, el campo se marca en rojo y te dice qué falla.",
  },
];

/** Tutorial del editor abierto por el usuario: solo explica, no escribe en su ficha. */
export const tutorialEditorProveedor: DefinicionTutorial = {
  titulo: "Ficha de proveedor",
  pasos: PASOS_EDITOR.map(({ escribir: _, ...paso }) => paso),
};

export const tutorialProveedores: DefinicionTutorial = {
  titulo: "Proveedores",
  alSalir: () => (editorAbierto() ? cerrarEditor() : undefined),
  pasos: [
    {
      titulo: "Bienvenido a Proveedores",
      texto: "Aquí guardas las fichas de las empresas y profesionales que te venden. Cuando registres un gasto o hagas un pedido, sus datos se rellenarán solos.\n\nUsa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: marca("lista"),
      antes: cerrarEditor,
      titulo: "La lista de proveedores",
      texto: "Todos tus proveedores con sus datos principales y la retención que les aplicas. Muévete con ↑ y ↓; Intro o doble clic abre la ficha.",
    },
    {
      elemento: marca("buscar"),
      antes: cerrarEditor,
      titulo: "Buscar",
      texto: "Escribe parte del código, del nombre o del NIF y la lista se filtra al momento. Atajo: / o Ctrl+F; Esc borra la búsqueda.",
    },
    {
      elemento: marca("editar"),
      antes: cerrarEditor,
      titulo: "Editar",
      texto: "Abre la ficha del proveedor seleccionado. Atajo: Intro.",
    },
    {
      elemento: marca("borrar"),
      antes: cerrarEditor,
      titulo: "Borrar",
      texto: "Elimina el proveedor seleccionado tras pedirte confirmación. Los gastos que ya registraste conservan sus datos. Atajo: Supr.",
    },
    {
      elemento: marca("nuevo"),
      antes: cerrarEditor,
      clic: true,
      titulo: "Nuevo proveedor",
      texto: "Da de alta un proveedor. Atajo: Ins.\n\nPulsa «Hazlo por mí» y lo abro yo para enseñarte la ficha.",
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
      texto: "Abajo tienes siempre las teclas de esta pantalla. Con F1 vuelves a ver este tutorial cuando quieras.",
    },
    {
      titulo: "¡Listo!",
      texto: "Ya sabes manejar los proveedores. Pulsa F1 en cualquier pantalla para ver su tutorial.",
    },
  ],
};
