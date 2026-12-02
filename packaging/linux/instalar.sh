#!/bin/sh
# Instala a calculadora para o usuário atual, sem precisar de sudo:
# o executável vai para ~/.local/bin, o atalho para o menu de aplicativos
# e o ícone para ~/.local/share/icons (menu, barra de tarefas e Alt+Tab).
set -e
cd "$(dirname "$0")"
DADOS="${XDG_DATA_HOME:-$HOME/.local/share}"
ICONES="$DADOS/icons/hicolor"
mkdir -p "$HOME/.local/bin" "$DADOS/applications"
install -m 755 calculadora "$HOME/.local/bin/calculadora"
for n in 32 48 64 128 256; do
  install -D -m 644 "icones/calculadora-financeira-$n.png" "$ICONES/${n}x${n}/apps/calculadora-financeira.png"
done
install -D -m 644 icones/calculadora-financeira.svg "$ICONES/scalable/apps/calculadora-financeira.svg"
sed "s|^Exec=.*|Exec=$HOME/.local/bin/calculadora|" calculadora-financeira.desktop \
  > "$DADOS/applications/calculadora-financeira.desktop"
# Se já existir um cache de ícones, atualiza para o novo ícone aparecer.
if [ -f "$ICONES/icon-theme.cache" ] && command -v gtk-update-icon-cache >/dev/null; then
  gtk-update-icon-cache -q -t -f "$ICONES" || true
fi
if command -v update-desktop-database >/dev/null; then
  update-desktop-database -q "$DADOS/applications" || true
fi
echo "Pronto. Procure \"Calculadora Financeira\" no menu ou rode: $HOME/.local/bin/calculadora"
