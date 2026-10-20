#!/usr/bin/env bash
# Lanza la demo de FactuCont 5 en su prefijo de Wine aislado.
export WINEPREFIX="$HOME/.wine-factucont" WINEDEBUG=-all
cd "$WINEPREFIX/drive_c/Binarema/FC5" && exec wine FactuCont.exe "$@"
