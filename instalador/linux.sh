#!/bin/sh
# Pacote do Linux Mint: sh instalador/linux.sh <programa compilado> <pasta de saída>
set -eu
raiz=$(cd "$(dirname "$0")/.." && pwd)
versao=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$raiz/Cargo.toml" | head -n 1)
p=$(mktemp -d)
trap 'rm -rf "$p"' EXIT
chmod 755 "$p"

install -Dm755 "$1" "$p/usr/games/bora-gnomo"
install -Dm644 "$raiz/instalador/bora-gnomo.desktop" "$p/usr/share/applications/bora-gnomo.desktop"
install -Dm644 "$raiz/crates/jogo/icone.png" "$p/usr/share/icons/hicolor/256x256/apps/bora-gnomo.png"
install -Dm644 "$raiz/instalador/LICENCAS.txt" "$p/usr/share/doc/bora-gnomo/copyright"

# Depois do libasound2 vem o que o jogo só procura ao abrir a janela: o compilador não tem como avisar que falta.
mkdir "$p/DEBIAN"
cat > "$p/DEBIAN/control" <<FIM
Package: bora-gnomo
Version: $versao
Architecture: amd64
Section: games
Priority: optional
Maintainer: in100tiva <in100tiva@users.noreply.github.com>
Installed-Size: $(du -sk "$p/usr" | cut -f1)
Depends: libc6 (>= 2.35), libgcc-s1, libasound2, libvulkan1, mesa-vulkan-drivers | vulkan-icd, libx11-6, libx11-xcb1, libxcb1, libxcursor1, libxi6, libxkbcommon0, libxkbcommon-x11-0
Recommends: libasound2-plugins, zenity
Description: vila de gnomos preguiçosos
 Eles só trabalham se você cutucar. Você é uma mão que desce do céu e tenta
 fazer uma vila de gnomos preguiçosos sobreviver à noite.
FIM

mkdir -p "$2"
# xz, porque os sistemas mais antigos não abrem zstd.
dpkg-deb --root-owner-group -Zxz --build "$p" "$2/bora-gnomo_${versao}_amd64.deb"
