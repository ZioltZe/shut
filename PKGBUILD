pkgname=shut
pkgver=0.1.0
pkgrel=1
arch=('x86_64')
depends=('gcc-libs' 'glibc' 'libglvnd' 'libx11' 'libxcb' 'libxkbcommon' 'wayland')
source=('shut')
sha256sums=('SKIP')

package() {
    install -Dm755 "$srcdir/shut" "$pkgdir/usr/bin/shut"
}
