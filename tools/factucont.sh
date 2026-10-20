#!/usr/bin/env bash
# Lanza la demo de FactuCont 5 en su prefijo de Wine aislado.
# Los errores de Wine van a re/logs/ para diagnosticar cuelgues.
export WINEPREFIX="$HOME/.wine-factucont" WINEDEBUG="err+all,fixme-all"
LOG="$(dirname "$0")/../re/logs/factucont-$(date +%Y%m%d-%H%M%S).log"
mkdir -p "$(dirname "$LOG")"
cd "$WINEPREFIX/drive_c/Binarema/FC5" && exec wine FactuCont.exe "$@" 2>"$LOG"
