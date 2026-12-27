#!/usr/bin/env bash
# Writes the PKGBUILD of `hitechcloud-mail-bin` for Arch Linux (and Manjaro, EndeavourOS) to stdout:
# the release's tarballs, unpacked into /usr, each checked by its SHA-256.
#
#   scripts/pkgbuild.sh <version> <folder with both tarballs> > PKGBUILD
#
# The Linux workflow attaches it to every release, so on Arch:
#
#   curl -LO https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases/latest/download/PKGBUILD
#   makepkg -si
#
# The same file goes to the AUR as hitechcloud-mail-bin (with `makepkg --printsrcinfo > .SRCINFO`).
set -euo pipefail

version="${1:?usage: pkgbuild.sh <version> <folder>}"
folder="${2:?usage: pkgbuild.sh <version> <folder>}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "error: not a version: $version" >&2; exit 1; }

sum() {
  local file="$folder/hitechcloud-mail-$version-linux-$1.tar.gz"
  [ -f "$file" ] || { echo "error: no $file" >&2; exit 1; }
  sha256sum "$file" | cut -d' ' -f1
}
x86_64="$(sum x86_64)"
aarch64="$(sum aarch64)"

cat <<EOF
# Maintainer: HiTechCloud Mail <support@hitechcloud.vn>
# Made by scripts/pkgbuild.sh in github.com/hitechcloudvn/hitechcloud-mail-desktop for each release.
pkgname=hitechcloud-mail-bin
pkgver=$version
pkgrel=1
pkgdesc="A calm, fast email client"
arch=('x86_64' 'aarch64')
url="https://hitechcloud.vn"
license=('GPL-3.0-or-later')
# The libraries the binary links (OpenSSL 3's libcrypto: Arch's openssl is 4), and Vulkan
# and fontconfig, which it opens at run time. WPE WebKit comes inside (/usr/lib/hitechcloud-mail), with
# what it takes from the system: its sandbox (bubblewrap, xdg-dbus-proxy), TLS
# (glib-networking) and screen readers (at-spi2-core). Spell checking (Enchant, inside)
# reads the system's Hunspell dictionaries.
depends=('glibc' 'libgcc' 'libstdc++' 'glib2' 'libsoup3' 'libxkbcommon' 'libxkbcommon-x11'
         'libxcb' 'openssl-3' 'freetype2' 'fontconfig' 'vulkan-icd-loader' 'hicolor-icon-theme'
         'bubblewrap' 'xdg-dbus-proxy' 'glib-networking' 'at-spi2-core' 'libepoxy' 'libdrm'
         'expat' 'libgcrypt' 'libseccomp' 'libtasn1' 'libwebp' 'lcms2' 'sqlite' 'harfbuzz'
         'libpng' 'xz' 'zlib' 'mesa')
optdepends=('vulkan-driver: drawing on the GPU'
            'hunspell-en_us: spell checking in English (or another hunspell-* dictionary)'
            'org.freedesktop.secrets: keeping sign-ins (GNOME Keyring, KWallet)')
provides=('hitechcloud-mail')
conflicts=('hitechcloud-mail')
options=('!strip' '!debug')
source_x86_64=("https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases/download/v\${pkgver}/hitechcloud-mail-\${pkgver}-linux-x86_64.tar.gz")
source_aarch64=("https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases/download/v\${pkgver}/hitechcloud-mail-\${pkgver}-linux-aarch64.tar.gz")
sha256sums_x86_64=('$x86_64')
sha256sums_aarch64=('$aarch64')

package() {
  cd "hitechcloud-mail-\${pkgver}-linux-\${CARCH}"
  install -Dm755 bin/hitechcloud-mail "\$pkgdir/usr/bin/hitechcloud-mail"
  install -Dm755 bin/hitechcloud-mail-mcp "\$pkgdir/usr/bin/hitechcloud-mail-mcp"
  if [ -d lib/hitechcloud-mail ]; then
    install -d "\$pkgdir/usr/lib"
    cp -a lib/hitechcloud-mail "\$pkgdir/usr/lib/hitechcloud-mail"
  fi
  install -Dm644 share/applications/vn.hitechcloud.mail.desktop -t "\$pkgdir/usr/share/applications"
  install -Dm644 share/metainfo/vn.hitechcloud.mail.metainfo.xml -t "\$pkgdir/usr/share/metainfo"
  local icon
  for icon in share/icons/hicolor/*/apps/vn.hitechcloud.mail.png; do
    install -Dm644 "\$icon" "\$pkgdir/usr/\$icon"
  done
  install -Dm644 LICENSE APP_STORE_EXCEPTION.md -t "\$pkgdir/usr/share/licenses/\$pkgname"
}
EOF
