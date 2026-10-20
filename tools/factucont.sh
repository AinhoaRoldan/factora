#!/usr/bin/env bash
# Lanza la demo de FactuCont 5 en su prefijo de Wine aislado.
# Los errores de Wine van a re/logs/ para diagnosticar cuelgues.
export WINEPREFIX="$HOME/.wine-factucont" WINEDEBUG="err+all,fixme-all"
LOG="$(dirname "$0")/../re/logs/factucont-$(date +%Y%m%d-%H%M%S).log"
mkdir -p "$(dirname "$LOG")"
# El escritorio virtual (evita diálogos ocultos) se configura en el registro del prefijo:
#   HKCU\Software\Wine\AppDefaults\FactuCont.exe\Explorer  Desktop=FactuCont
#   HKCU\Software\Wine\Explorer\Desktops                    FactuCont=1600x900
cd "$WINEPREFIX/drive_c/Binarema/FC5" && exec wine FactuCont.exe "$@" 2>"$LOG"
