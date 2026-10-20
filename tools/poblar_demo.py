"""Crea una empresa de demostración con datos de todos los módulos hablando MCP con factora-mcp.

Uso: python3 -I tools/poblar_demo.py [--binario target/debug/factora-mcp] [--datos DIR]

Sin --datos usa la carpeta de la aplicación de escritorio, así que la empresa aparece al abrir
Factora. Todos los datos son inventados (nombres, NIF e IBAN con dígitos de control válidos).
"""
import argparse
import json
import random
import subprocess
import sys
from datetime import date, timedelta

parser = argparse.ArgumentParser()
parser.add_argument("--binario", default="target/debug/factora-mcp")
parser.add_argument("--datos")
args = parser.parse_args()

orden = [args.binario] + (["--datos", args.datos] if args.datos else [])
proceso = subprocess.Popen(orden, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
peticiones = 0


def enviar(mensaje):
    proceso.stdin.write(json.dumps(mensaje) + "\n")
    proceso.stdin.flush()


def pedir(metodo, parametros):
    global peticiones
    peticiones += 1
    enviar({"jsonrpc": "2.0", "id": peticiones, "method": metodo, "params": parametros})
    while True:
        respuesta = json.loads(proceso.stdout.readline())
        if respuesta.get("id") == peticiones:
            return respuesta


def h(nombre, **argumentos):
    """Llama a una herramienta y devuelve su resultado estructurado (o el texto)."""
    r = pedir("tools/call", {"name": nombre, "arguments": argumentos})
    resultado = r.get("result", {})
    if resultado.get("isError") or "error" in r:
        proceso.kill()
        raise SystemExit(f"{nombre}: {json.dumps(r, ensure_ascii=False)[:800]}")
    return resultado.get("structuredContent") or (resultado.get("content") or [{}])[0].get("text")


# --- Identificadores con dígito de control válido ---

def nif_persona(numero):
    return f"{numero:08d}" + "TRWAGMYFPDXBNJZSQVHLCKE"[numero % 23]


def cif(letra, numero):
    cifras = f"{numero:07d}"
    pares = sum(int(c) for c in cifras[1::2])
    impares = sum(sum(divmod(int(c) * 2, 10)) for c in cifras[0::2])
    control = (10 - (pares + impares) % 10) % 10
    # Organismos públicos y entidades extranjeras llevan una letra de control.
    return f"{letra}{cifras}{'JABCDEFGHI'[control] if letra in 'PQRSNW' else control}"


def iban(banco, oficina, cuenta):
    def dc(cifras):
        pesos = [1, 2, 4, 8, 5, 10, 9, 7, 3, 6]
        d = 11 - sum(int(c) * p for c, p in zip(cifras, pesos)) % 11
        return {10: 1, 11: 0}.get(d, d)

    ccc = f"{banco:04d}{oficina:04d}{dc('00' + f'{banco:04d}{oficina:04d}')}{dc(f'{cuenta:010d}')}{cuenta:010d}"
    control = 98 - int(ccc + "142800") % 97
    return f"ES{control:02d}{ccc}"


random.seed(2026)
HOY = date(2026, 10, 20)
EJERCICIO = 2026


def dia(mes, d):
    return date(EJERCICIO, mes, d).isoformat()


# --- Empresa ---

pedir("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "poblar_demo", "version": "1"}})
enviar({"jsonrpc": "2.0", "method": "notifications/initialized"})

empresa = h("empresas_crear", datos={
    "nombre": "Suministros Aranda (demostración)", "nombre_fiscal": "Suministros Aranda, S.L.", "nif": cif("B", 4718293),
    "direccion": "Calle Mayor, 14", "codigo_postal": "09400", "poblacion": "Aranda de Duero", "provincia": "Burgos",
    "telefono": "947 500 123", "email": "administracion@suministros-aranda.example", "web": "suministros-aranda.example",
    "iban": iban(2100, 1234, 1122334455), "bic": "CAIXESBBXXX", "ejercicio": EJERCICIO,
    "epigrafes_gasto": ["Compras de mercaderías", "Suministros", "Alquileres", "Servicios profesionales", "Transportes"],
})
print("Empresa creada:", json.dumps(empresa, ensure_ascii=False)[:200])
nif_empresa = cif("B", 4718293)
identificador = h("remesas_identificador_acreedor", nif=nif_empresa)
h("empresa_actualizar", datos={
    "nombre": "Suministros Aranda (demostración)", "nombre_fiscal": "Suministros Aranda, S.L.", "nif": nif_empresa,
    "direccion": "Calle Mayor, 14", "codigo_postal": "09400", "poblacion": "Aranda de Duero", "provincia": "Burgos",
    "telefono": "947 500 123", "email": "administracion@suministros-aranda.example", "web": "suministros-aranda.example",
    "iban": iban(2100, 1234, 1122334455), "bic": "CAIXESBBXXX", "ejercicio": EJERCICIO,
    "identificador_sepa": identificador if isinstance(identificador, str) else identificador.get("identificador", ""),
    "epigrafes_gasto": ["Compras de mercaderías", "Suministros", "Alquileres", "Servicios profesionales", "Transportes"],
})

# --- Listas, formas de pago y configuración ---

h("listas_guardar", lista="familias", valores=["Ferretería", "Pinturas", "Electricidad", "Jardín", "Ropa laboral", "Alimentación"])
h("listas_guardar", lista="rutas", valores=["Centro", "Ribera", "Sierra"])
formas = {
    "contado": {"nombre": "Contado", "vencimientos": [{"cantidad": 0, "unidad": "dias"}]},
    "30": {"nombre": "Giro 30 días", "vencimientos": [{"cantidad": 30, "unidad": "dias"}]},
    "30-60": {"nombre": "Giro 30 y 60 días", "vencimientos": [{"cantidad": 30, "unidad": "dias"}, {"cantidad": 60, "unidad": "dias"}]},
    "mes": {"nombre": "Recibo a un mes", "vencimientos": [{"cantidad": 1, "unidad": "meses"}]},
}
existentes = {f["forma"]["nombre"] if "forma" in f else f.get("nombre") for f in (lambda r: r.get("elementos", r) if isinstance(r, dict) else r)(h("formas_pago_listar"))}
for forma in formas.values():
    if forma["nombre"] not in existentes:
        h("formas_pago_crear", forma=forma)
h("correo_configurar", configuracion={"modo": "carpeta", "carpeta": "/tmp/factora-correo-demo",
                                      "remitente_nombre": "Suministros Aranda", "remitente_email": "administracion@suministros-aranda.example",
                                      "firma": "Un saludo,\nSuministros Aranda, S.L.\n947 500 123"})

# --- Agentes, clientes y proveedores ---

agentes = [h("agentes_crear", datos=d)["id"] for d in [
    {"codigo": "01", "nombre": "Lucía Bermejo", "comision": "5", "rutas": ["Centro"]},
    {"codigo": "02", "nombre": "Andrés Pastor", "comision": "4", "rutas": ["Ribera", "Sierra"]},
    {"codigo": "03", "nombre": "Marta Gil (mostrador)", "comision": "2", "rutas": []},
]]

poblaciones = [("09400", "Aranda de Duero", "Burgos"), ("09300", "Roa", "Burgos"), ("42300", "El Burgo de Osma", "Soria"),
               ("40300", "Sepúlveda", "Segovia"), ("09001", "Burgos", "Burgos"), ("47001", "Valladolid", "Valladolid")]
datos_clientes = [
    ("Construcciones Duero, S.L.", cif("B", 1234567), False, True),
    ("Talleres Ribera, S.A.", cif("A", 2345678), False, True),
    ("Ayuntamiento de Roa", cif("P", 940000), False, False),
    ("Bodegas Valdelosfrailes, S.L.", cif("B", 3456789), False, True),
    ("Javier Ortega Sanz", nif_persona(12345678), False, False),
    ("Reformas Hermanos Cuesta, S.C.", cif("J", 4567890), False, True),
    ("Ferretería La Sierra (recargo)", nif_persona(23456789), True, False),
    ("Hostal El Cruce, S.L.", cif("B", 5678901), False, True),
    ("Elena Martín Rubio", nif_persona(34567890), False, False),
    ("Cooperativa Agraria Ribera", cif("F", 6789012), False, True),
    ("Instalaciones Eléctricas Moral", cif("B", 7890123), False, False),
    ("Jardinería Los Pinos, S.L.", cif("B", 8901234), False, True),
]
clientes = []
for i, (nombre, nif, recargo, domiciliado) in enumerate(datos_clientes):
    cp, poblacion, provincia = poblaciones[i % len(poblaciones)]
    datos = {"nombre": nombre, "nif": nif, "direccion": f"Calle {['Real', 'Nueva', 'del Sol', 'Ancha'][i % 4]}, {i * 3 + 2}",
             "codigo_postal": cp, "poblacion": poblacion, "provincia": provincia, "telefono": f"947 {510 + i:03d} {100 + i * 7:03d}",
             "email": f"cliente{i + 1}@correo.example", "recargo_equivalencia": recargo,
             "agente_id": agentes[i % 2], "ruta": ["Centro", "Ribera", "Sierra"][i % 3], "tarifa": 2 if i in (0, 5) else 1}
    if domiciliado:
        datos |= {"iban": iban(2038 + i, 1000 + i, 9000000 + i * 1111), "mandato_referencia": f"MANDATO-{i + 1:04d}", "mandato_fecha": dia(1, 10)}
    clientes.append(h("clientes_crear", datos=datos)["id"])

datos_proveedores = [
    ("Distribuciones Ferreteras del Norte, S.A.", cif("A", 1112223), 0),
    ("Pinturas Castilla, S.L.", cif("B", 2223334), 0),
    ("Material Eléctrico Burgos, S.L.", cif("B", 3334445), 0),
    ("Iberdrola Clientes, S.A.U.", cif("A", 4445556), 1),
    ("Inmobiliaria Plaza Mayor, S.L.", cif("B", 5556667), 2),
    ("Asesoría Gómez y Asociados", nif_persona(45678901), 3),
    ("Transportes Esla, S.L.", cif("B", 6667778), 4),
]
proveedores = []
for i, (nombre, nif, epigrafe) in enumerate(datos_proveedores):
    cp, poblacion, provincia = poblaciones[(i + 2) % len(poblaciones)]
    proveedores.append(h("proveedores_crear", datos={
        "nombre": nombre, "nif": nif, "direccion": f"Polígono Industrial, nave {i + 4}", "codigo_postal": cp,
        "poblacion": poblacion, "provincia": provincia, "telefono": f"983 {300 + i:03d} {200 + i:03d}",
        "email": f"proveedor{i + 1}@correo.example", "epigrafe": epigrafe,
        "retencion": "15" if i == 5 else "0", "contacto": ["Pedro", "Rosa", "Luis", "Atención", "Carmen", "Íñigo", "Sara"][i]})["id"])

# --- Artículos ---

catalogo = [
    # código, descripción, familia, proveedor, compra, venta, iva, existencias, mínimo
    ("TOR-M6", "Tornillo métrica 6 (caja 100)", "Ferretería", 0, "3.20", "6.50", "21", "80", "20"),
    ("TAC-8", "Taco nailon 8 mm (caja 100)", "Ferretería", 0, "1.90", "4.20", "21", "60", "15"),
    ("MART-500", "Martillo de carpintero 500 g", "Ferretería", 0, "6.80", "14.90", "21", "12", "4"),
    ("DESTO-SET", "Juego de destornilladores (8 piezas)", "Ferretería", 0, "9.50", "21.00", "21", "10", "3"),
    ("CERR-40", "Cerradura de seguridad 40 mm", "Ferretería", 0, "18.00", "36.00", "21", "3", "5"),
    ("PINT-BL15", "Pintura plástica blanca 15 l", "Pinturas", 1, "28.00", "54.00", "21", "25", "6"),
    ("PINT-ESM", "Esmalte sintético 750 ml", "Pinturas", 1, "7.40", "13.90", "21", "30", "8"),
    ("RODILLO-22", "Rodillo antigota 22 cm", "Pinturas", 1, "3.10", "6.90", "21", "40", "10"),
    ("CINTA-PINT", "Cinta de carrocero 48 mm", "Pinturas", 1, "1.20", "2.95", "21", "2", "12"),
    ("CABLE-2.5", "Cable unipolar 2,5 mm (rollo 100 m)", "Electricidad", 2, "32.00", "59.00", "21", "15", "4"),
    ("LED-9W", "Bombilla LED E27 9 W", "Electricidad", 2, "1.60", "3.90", "21", "120", "30"),
    ("ENCH-SCH", "Enchufe schuko empotrable", "Electricidad", 2, "2.30", "5.50", "21", "45", "10"),
    ("MANG-25", "Manguera de jardín 25 m", "Jardín", 0, "14.00", "29.00", "21", "8", "3"),
    ("ABONO-5", "Abono universal 5 kg", "Jardín", 0, "5.20", "11.50", "10", "20", "5"),
    ("SEM-CESP", "Semillas de césped 1 kg", "Jardín", 0, "6.00", "12.80", "10", "14", "4"),
]
articulos = {}
for codigo, descripcion, familia, prov, compra, venta, iva, existencias, minimo in catalogo:
    articulos[codigo] = (h("articulos_crear", datos={
        "codigo": codigo, "descripcion": descripcion, "familia": familia, "proveedor_id": proveedores[prov],
        "precio_compra": compra, "iva": iva, "existencias_iniciales": str(int(existencias) * 4), "existencias_minimas": minimo,
        "tarifas": [{"precio": venta}, {"precio": f"{float(venta) * 0.92:.2f}"}, {"precio": f"{float(venta) * 0.85:.2f}"}]})["id"],
        descripcion, venta, iva)

# Tallas, colores y lotes.
h("variantes_activar", usar_tallas=True, usar_colores=True, usar_trazabilidad=True)
for codigo, descripcion, compra, venta in [("CHAQ-ALTA", "Chaqueta alta visibilidad", "18.00", "38.00"),
                                           ("BOTA-SEG", "Bota de seguridad S3", "24.00", "52.00")]:
    articulos[codigo] = (h("articulos_crear", datos={
        "codigo": codigo, "descripcion": descripcion, "familia": "Ropa laboral", "precio_compra": compra, "iva": "21",
        "tarifas": [{"precio": venta}, {}, {}]})["id"], descripcion, venta, "21")
h("variantes_articulo_guardar", articulo_id=articulos["CHAQ-ALTA"][0], variantes={
    "tallas": ["S", "M", "L", "XL"], "colores": ["Amarillo", "Naranja"],
    "combinaciones": [{"talla": t, "color": c, "existencias_iniciales": e, "existencias_minimas": "2"}
                      for t, c, e in [("S", "Amarillo", "3"), ("M", "Amarillo", "6"), ("L", "Amarillo", "5"),
                                      ("XL", "Amarillo", "1"), ("M", "Naranja", "4"), ("L", "Naranja", "4")]]})
h("variantes_articulo_guardar", articulo_id=articulos["BOTA-SEG"][0], variantes={
    "tallas": ["39", "40", "41", "42", "43", "44"],
    "combinaciones": [{"talla": t, "existencias_iniciales": "4", "existencias_minimas": "1"} for t in ["39", "40", "41", "42", "43", "44"]]})
for codigo, descripcion, compra, venta in [("SEM-TOM", "Semilla de tomate (sobre)", "0.80", "1.95"),
                                           ("FITO-1L", "Fitosanitario ecológico 1 l", "6.50", "13.50")]:
    articulos[codigo] = (h("articulos_crear", datos={
        "codigo": codigo, "descripcion": descripcion, "familia": "Jardín", "precio_compra": compra, "iva": "10",
        "tarifas": [{"precio": venta}, {}, {}]})["id"], descripcion, venta, "10")
    h("lotes_trazabilidad_articulo", articulo_id=articulos[codigo][0], activa=True)
h("lotes_guardar", lote={"articulo_id": articulos["FITO-1L"][0], "lote": "FT-0101", "caducidad": dia(10, 30), "existencias_iniciales": "6"})


def linea(codigo, cantidad, descuento="0", precio=None, **extra):
    ident, descripcion, venta, iva = articulos[codigo]
    return {"articulo_id": ident, "codigo": codigo, "descripcion": descripcion, "cantidad": str(cantidad),
            "precio": precio or venta, "iva": iva, "descuento": descuento, **extra}


def lineas_al_azar(n):
    codigos = random.sample([c for c in catalogo_codigos], n)
    return [linea(c, random.choice([4, 6, 10, 15, 24, 30]), random.choice(["0", "0", "5", "10"])) for c in codigos]


catalogo_codigos = [c[0] for c in catalogo]

# --- Compras: pedidos y gastos ---

gastos = []
for mes in range(1, 11):
    # Alquiler, luz y asesoría todos los meses; mercadería cada mes de un proveedor distinto.
    gastos.append(h("documentos_crear", datos={"tipo": "gasto", "fecha": dia(mes, 1), "tercero": {"id": proveedores[4]},
        "referencia_externa": f"ALQ-{mes:02d}", "epigrafe": 2, "condiciones": {"retencion": "19"},
        "lineas": [{"descripcion": f"Alquiler del local, mes {mes}", "cantidad": "1", "precio": "850.00", "iva": "21"}]})["id"])
    gastos.append(h("documentos_crear", datos={"tipo": "gasto", "fecha": dia(mes, 8), "tercero": {"id": proveedores[3]},
        "referencia_externa": f"FE-{EJERCICIO}{mes:02d}77", "epigrafe": 1,
        "lineas": [{"descripcion": "Suministro eléctrico", "cantidad": "1", "precio": f"{140 + mes * 9:.2f}", "iva": "21"}]})["id"])
    if mes % 3 == 0:
        gastos.append(h("documentos_crear", datos={"tipo": "gasto", "fecha": dia(mes, 28), "tercero": {"id": proveedores[5]},
            "referencia_externa": f"AS-{mes // 3}T", "epigrafe": 3, "condiciones": {"retencion": "15"},
            "lineas": [{"descripcion": f"Honorarios de asesoría, {mes // 3}.º trimestre", "cantidad": "1", "precio": "360.00", "iva": "21"}]})["id"])
    prov = mes % 3
    compras = [c for c in catalogo if c[3] == prov]
    gastos.append(h("documentos_crear", datos={"tipo": "gasto", "fecha": dia(mes, 12), "tercero": {"id": proveedores[prov]},
        "referencia_externa": f"F{prov + 1}-{mes:02d}{EJERCICIO % 100}", "epigrafe": 0, "forma_pago": formas["30"],
        "lineas": [linea(c[0], random.choice([30, 40, 60]), precio=c[4]) for c in compras]})["id"])
# Compra con lotes y caducidad.
h("documentos_crear", datos={"tipo": "gasto", "fecha": dia(9, 15), "tercero": {"id": proveedores[0]}, "referencia_externa": "DFN-9921",
    "epigrafe": 0, "lineas": [linea("SEM-TOM", 200, precio="0.80", lote="ST-2601", caducidad="2027-03-31"),
                              linea("FITO-1L", 24, precio="6.50", lote="FT-0102", caducidad=dia(11, 15)),
                              linea("FITO-1L", 24, precio="6.50", lote="FT-0103", caducidad="2027-05-30")]})
# Transporte de una compra y furgoneta (bien de inversión).
h("documentos_crear", datos={"tipo": "gasto", "fecha": dia(4, 3), "tercero": {"id": proveedores[6]}, "referencia_externa": "TE-118",
    "epigrafe": 4, "lineas": [{"descripcion": "Portes de mercancía", "cantidad": "1", "precio": "95.00", "iva": "21"}]})
furgoneta = h("documentos_crear", datos={"tipo": "gasto", "fecha": dia(3, 14), "tercero": {"nombre": "Automoción Aranda, S.A.", "nif": cif("A", 7778889)},
    "referencia_externa": "VN-2026-044", "lineas": [{"descripcion": "Furgoneta de reparto", "cantidad": "1", "precio": "18500.00", "iva": "21"}]})["id"]
h("fiscal_bienes_crear", datos={"descripcion": "Furgoneta de reparto", "fecha_adquisicion": dia(3, 14), "valor_adquisicion": "18500.00",
    "iva": "21", "proveedor": "Automoción Aranda, S.A.", "referencia_factura": "VN-2026-044", "gasto_id": furgoneta, "porcentaje_anual": "16"})
h("fiscal_bienes_crear", datos={"descripcion": "Ordenador y TPV del mostrador", "fecha_adquisicion": dia(1, 20), "valor_adquisicion": "1450.00",
    "iva": "21", "proveedor": "Informática Duero", "referencia_factura": "ID-0071", "porcentaje_anual": "25"})

# Pedidos a proveedor: uno recibido y otro pendiente.
pedido = h("documentos_crear", datos={"tipo": "pedido_proveedor", "fecha": dia(10, 2), "tercero": {"id": proveedores[1]}, "referencia_externa": "PC-1006",
    "lineas": [linea("CINTA-PINT", 48, precio="1.20"), linea("PINT-BL15", 10, precio="28.00")]})["id"]
h("documentos_recibir_pedido", id=pedido, recibido=True)
h("documentos_convertir", ids=[pedido], destino="gasto", opciones={"fecha": dia(10, 6)})
h("documentos_crear", datos={"tipo": "pedido_proveedor", "fecha": dia(10, 16), "tercero": {"id": proveedores[2]},
    "lineas": [linea("CABLE-2.5", 6, precio="32.00"), linea("LED-9W", 100, precio="1.60")]})

# --- Ventas ---

presupuestos = []
for i, mes in enumerate([2, 4, 6, 8, 9, 10]):
    presupuestos.append(h("documentos_crear", datos={"tipo": "presupuesto", "fecha": dia(mes, 5 + i), "tercero": {"id": clientes[i]},
        "agente_id": agentes[i % 2], "lineas": lineas_al_azar(3), "notas": "Validez del presupuesto: 30 días."})["id"])
# Dos presupuestos aceptados: uno pasa a albarán y otro a factura.
h("documentos_convertir", ids=[presupuestos[0]], destino="albaran", opciones={"fecha": dia(2, 20)})
h("documentos_convertir", ids=[presupuestos[2]], destino="factura", opciones={"fecha": dia(6, 25)})

albaranes = []
for i in range(10):
    mes = 3 + i % 8
    albaranes.append((h("documentos_crear", datos={"tipo": "albaran", "fecha": dia(mes, 10 + i), "tercero": {"id": clientes[i % 4]},
        "agente_id": agentes[i % 2], "lineas": lineas_al_azar(2)})["id"], clientes[i % 4], mes))
# Facturar a la vez los albaranes de los meses 3 a 8 (una factura por cliente); los de septiembre y octubre quedan pendientes.
h("documentos_facturar", ids=[a for a, _, mes in albaranes if mes <= 8], destino="factura", opciones={"fecha": dia(8, 31)})

facturas = []
for i in range(36):
    mes = 1 + i * 10 // 36
    cliente = i % len(clientes)
    forma = [formas["contado"], formas["30"], formas["30-60"], formas["mes"]][i % 4]
    fecha = min(date(EJERCICIO, mes, 3 + (i * 7) % 24), HOY - timedelta(days=1)).isoformat()
    facturas.append(h("documentos_crear", datos={"tipo": "factura", "fecha": fecha, "tercero": {"id": clientes[cliente]},
        "agente_id": agentes[cliente % 2], "forma_pago": forma, "condiciones": {"descuento_general": "3" if i % 5 == 0 else "0"},
        "lineas": lineas_al_azar(random.randint(2, 4))})["id"])
# Una factura grande para que Construcciones Duero supere el límite del modelo 347.
facturas.append(h("documentos_crear", datos={"tipo": "factura", "fecha": dia(5, 18), "tercero": {"id": clientes[0]}, "forma_pago": formas["30-60"],
    "lineas": [linea("PINT-BL15", 60, "8"), linea("CABLE-2.5", 20, "5"), linea("CERR-40", 15)]})["id"])
# Factura en serie B, factura en borrador, factura anulada y rectificativa.
h("documentos_crear", datos={"tipo": "factura", "serie": "B", "fecha": dia(7, 7), "tercero": {"id": clientes[2]}, "lineas": lineas_al_azar(2)})
h("documentos_crear", datos={"tipo": "factura", "fecha": dia(10, 19), "tercero": {"id": clientes[8]}, "lineas": lineas_al_azar(2)}, emitir=False)
h("documentos_anular", id=facturas[5], motivo="Emitida por error al cliente equivocado")
h("documentos_rectificar", id=facturas[10], motivo="Devolución de mercancía defectuosa")

# Cobros: casi todos los plazos vencidos se marcan cobrados; algunos quedan pendientes o vencidos.
for numero, ident in enumerate(facturas):
    if ident in (facturas[5],):
        continue
    doc = h("documentos_obtener", id=ident)
    for plazo in doc.get("plazos", []):
        if plazo["vencimiento"] < dia(9, 1) and numero % 7 != 3:
            h("documentos_marcar_plazo", id=ident, numero=plazo["numero"], pagado=True)

# Tiques del mostrador.
for i in range(18):
    mes = 1 + i * 10 // 18
    h("documentos_crear", datos={"tipo": "tique", "fecha": dia(mes, 2 + i), "agente_id": agentes[2],
        "condiciones": {"iva_incluido": True},
        "lineas": [linea(c, random.choice([1, 1, 2])) for c in random.sample(catalogo_codigos, random.randint(1, 3))]})
h("documentos_crear", datos={"tipo": "tique", "fecha": dia(10, 18), "agente_id": agentes[2], "condiciones": {"iva_incluido": True},
    "lineas": [linea("CHAQ-ALTA", 1, talla="M", color="Amarillo"), linea("BOTA-SEG", 1, talla="42"),
               linea("FITO-1L", 2, lote="FT-0102")]})

# --- Bancos ---

cuenta = h("bancos_cuenta_crear", datos={"nombre": "CaixaBank cuenta principal", "iban": iban(2100, 1234, 1122334455), "bic": "CAIXESBBXXX",
    "saldo_inicial": "12500.00", "fecha_saldo_inicial": dia(1, 1)})["id"]
h("bancos_cuenta_crear", datos={"nombre": "Caja Rural ahorro", "iban": iban(3060, 1001, 2233445566), "bic": "BCOEESMM060",
    "saldo_inicial": "30000.00", "fecha_saldo_inicial": dia(1, 1)})
for mes in range(1, 11):
    h("bancos_apunte_crear", cuenta_id=cuenta, datos={"fecha": dia(mes, 2), "concepto": "Alquiler del local", "importe": "-850.00"})
    h("bancos_apunte_crear", cuenta_id=cuenta, datos={"fecha": dia(mes, 28), "concepto": "Nóminas", "importe": "-2350.00"})
    h("bancos_apunte_crear", cuenta_id=cuenta, datos={"fecha": dia(mes, 15), "concepto": "Ingreso de caja del mostrador", "importe": f"{1900 + mes * 37:.2f}"})
h("bancos_apunte_crear", cuenta_id=cuenta, datos={"fecha": dia(4, 20), "concepto": "Liquidación IVA 1T", "importe": "-1240.35"})
h("bancos_apunte_crear", cuenta_id=cuenta, datos={"fecha": dia(3, 30), "concepto": "Comisión de mantenimiento", "importe": "-18.00"})
# Algunos cobros de facturas a través del banco.
for ident in facturas[24:34]:
    doc = h("documentos_obtener", id=ident)
    for plazo in doc.get("plazos", []):
        if not plazo["pagado"] and plazo["vencimiento"] < HOY.isoformat():
            h("bancos_cobrar_plazo", cuenta_id=cuenta, documento_id=ident, numero=plazo["numero"], fecha=plazo["vencimiento"])

# --- Remesa SEPA con los plazos pendientes de clientes domiciliados ---

pendientes = h("remesas_recibos_pendientes")
lista = pendientes.get("elementos", pendientes) if isinstance(pendientes, dict) else pendientes
if any(r["domiciliable"] for r in lista):
    elegidos = [r["plazo"] for r in lista if r["domiciliable"]][:6]
    h("remesas_generar", solicitud={"plazos": elegidos, "omitir_no_domiciliables": True})

# --- Fiscal: liquidaciones guardadas de los tres primeros trimestres ---

for periodo in ["1T", "2T", "3T"]:
    h("fiscal_guardar_303", ejercicio=EJERCICIO, periodo=periodo, opciones={"computar_bienes": True, "computar_tiques": True})
    h("fiscal_guardar_130", ejercicio=EJERCICIO, periodo=periodo, opciones={"incluir_tiques": True})

# --- Correo: una factura enviada a la bandeja (modo carpeta) ---

h("correo_documento", id=facturas[-1])

resumen = h("documentos_listar")
total = len(resumen.get("elementos", [])) if isinstance(resumen, dict) else "?"
print(f"Listo: {len(clientes)} clientes, {len(proveedores)} proveedores, {len(articulos)} artículos, {total} documentos.")
proceso.kill()
