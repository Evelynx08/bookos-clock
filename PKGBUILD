pkgname=bookos-clock
pkgver=1.0.0
pkgrel=1
pkgdesc="Reloj, alarmas, mundial, cronómetro y cuenta atrás para BookOS"
arch=('x86_64')
url="https://github.com/bookos-os/bookos-clock"
license=('LicenseRef-BookOS')
depends=('webkit2gtk-4.1' 'gtk3' 'libayatana-appindicator' 'librsvg' 'libsoup3' 'libnotify' 'libpulse' 'libcanberra' 'ffmpeg')
makedepends=('rust' 'cargo' 'nodejs' 'npm' 'pkgconf' 'base-devel')
source=()
options=('!strip' '!debug')

build() {
  cd "$startdir/src-tauri"
  cargo build --release --locked
}

package() {
  install -Dm755 "$startdir/src-tauri/target/release/bookos-clock" \
    "$pkgdir/usr/bin/bookos-clock"

  install -Dm644 /dev/stdin "$pkgdir/usr/share/applications/bookos-clock.desktop" <<EOF
[Desktop Entry]
Name=Clock
Name[es]=Reloj
Comment=Reloj, alarmas y temporizador
Exec=bookos-clock
Icon=bookos-clock
Type=Application
Categories=Utility;Clock;
StartupNotify=true
StartupWMClass=bookos-clock
EOF

  [ -f "$startdir/src-tauri/icons/icon.png" ] && install -Dm644 "$startdir/src-tauri/icons/icon.png" \
    "$pkgdir/usr/share/icons/hicolor/512x512/apps/bookos-clock.png"
  [ -f "$startdir/src-tauri/icons/icon.svg" ] && install -Dm644 "$startdir/src-tauri/icons/icon.svg" \
    "$pkgdir/usr/share/icons/hicolor/scalable/apps/bookos-clock.svg"
}
