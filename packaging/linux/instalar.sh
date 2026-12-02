#!/bin/sh
# Instala a calculadora para o usuário atual, sem precisar de sudo:
# o executável vai para ~/.local/bin e o atalho para o menu de aplicativos.
set -e
cd "$(dirname "$0")"
mkdir -p "$HOME/.local/bin" "$HOME/.local/share/applications"
install -m 755 calculadora "$HOME/.local/bin/calculadora"
sed "s|^Exec=.*|Exec=$HOME/.local/bin/calculadora|" calculadora-financeira.desktop \
  > "$HOME/.local/share/applications/calculadora-financeira.desktop"
echo "Pronto. Procure \"Calculadora Financeira\" no menu ou rode: $HOME/.local/bin/calculadora"
