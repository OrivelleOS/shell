pkgname=orivelle-shell
pkgver=0.1.0
pkgrel=1
pkgdesc='OrivelleOS Liquid Glass shell assets'
arch=('any')
license=('GPL3')
source=('orivelle.css::assets/orivelle.css' 'index.html::demo/index.html' 'shell.css::demo/shell.css')
b2sums=('SKIP' 'SKIP' 'SKIP')

package() {
  install -Dm644 "$srcdir/orivelle.css" "$pkgdir/usr/share/orivelle/shell/orivelle.css"
  install -Dm644 "$srcdir/index.html" "$pkgdir/usr/share/orivelle/shell/demo/index.html"
  install -Dm644 "$srcdir/shell.css" "$pkgdir/usr/share/orivelle/shell/demo/shell.css"
}

