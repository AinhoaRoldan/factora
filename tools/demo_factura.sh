#!/usr/bin/env bash
# Crea en la demo (Xvfb :99, ventana Ingresos abierta en la serie general) la factura de
# referencia del paso 7 (5 líneas + dto. general 5 %). Argumentos: letras de atajo (Alt+letra) de las
# casillas a marcar tras las líneas: g=Acogido al RE, r=Retiene, x=Exento, v=IVA incluido.
# No guarda: deja el editor abierto.
cd "$(dirname "$0")/.."
export DISPLAY=:99
X=".tools/venv/bin/python -I tools/xctl.py"
linea(){ $X type "$1"; $X key Tab; sleep 0.3; $X type "$2"; $X key Tab; $X type "$3"; $X key Tab
         $X type "$4"; $X key Tab; $X type "$5"; $X key Tab; $X type "$6"; sleep 0.3; }
$X click 266 160; sleep 2
$X click 250 198; $X type 1; $X key Tab; sleep 1
linea A "Linea A" 1 "0,005" 0 21; $X key Down; sleep 0.6
linea B "Linea B" 1 "0,005" 0 21; $X key Down; sleep 0.6
linea C "Linea C" 3 "10,333" "7,5" 21; $X key Down; sleep 0.6
linea D "Linea D" "1,5" "19,99" 0 10; $X key Down; sleep 0.6
linea E "Linea E" 7 "0,155" 3 4; $X key Tab; sleep 0.5
for c in "$@"; do $X key "Alt_L+$c"; sleep 0.8; done
$X click 60 675; $X type 5; $X key Tab; sleep 1
