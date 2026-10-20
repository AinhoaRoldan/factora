#!/usr/bin/env bash
# Lanza la demo de FactuCont 5 en su prefijo de Wine aislado.
#
# Usa Wine 9.0 portable (Kron4ek) en ~/.local/share/wine-portable: con el Wine 11 del sistema
# las subventanas y los desplegables se muestran tarde o nunca (eventos retenidos).
# Prefijo win32: ~/.wine-factucont9 (C:\Binarema copiado del prefijo original + claves
# HKLM\Software\Borland y HKLM\Software\Binarema importadas).
#
# Variables opcionales: DISPLAY=:99 para la pantalla invisible (Xvfb).
# Los errores de Wine van a re/logs/.
WINE_DIR="$HOME/.local/share/wine-portable/wine-9.0-amd64/bin"
export WINEPREFIX="$HOME/.wine-factucont9" WINEDEBUG="err+all,fixme-all"
LOG="$(dirname "$0")/../re/logs/factucont-$(date +%Y%m%d-%H%M%S).log"
mkdir -p "$(dirname "$LOG")"
cd "$WINEPREFIX/drive_c/Binarema/FC5" && exec "$WINE_DIR/wine" FactuCont.exe "$@" 2>"$LOG"
