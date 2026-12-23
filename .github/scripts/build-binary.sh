#!/bin/sh
# Builds modules/oxmark.so with phpize and packs it as a PIE pre-packaged
# binary: php_oxmark-{version}_php{X.Y}-{arch}-{os}-{libc}-{ts}.zip in dist/.
# {version} is the release tag as is (vX.Y.Z): PIE names the asset it looks
# for after the Composer pretty version, which is the tag itself.
# Runs in an official `php` Alpine image, in an AlmaLinux 8 image or on a
# macOS runner. AlmaLinux 8 has no PHP 8.4+, so there the script first builds
# a minimal PHP from the source tarball given as second argument; ZTS=1 makes
# it thread-safe.
# usage: build-binary.sh <tag> [php.tar.xz]
set -eu
version=$1

if [ -f /etc/alpine-release ]; then
  apk add --no-cache $PHPIZE_DEPS clang-dev curl zip
  libc=musl
  # A cdylib needs a dynamically linked C runtime on musl.
  export RUSTFLAGS="-C target-feature=-crt-static"
elif [ -f /etc/almalinux-release ]; then
  dnf install -y -q autoconf clang-devel gcc-toolset-14 make xz zip >/dev/null
  # The enable script reads unset variables.
  set +u
  . /opt/rh/gcc-toolset-14/enable
  set -u
  libc=glibc
  # Only the headers, phpize and the CLI matter here. The ZTS flags are those
  # of the official images.
  mkdir /tmp/php
  tar -xJf "$2" -C /tmp/php --strip-components=1
  (
    cd /tmp/php
    ./configure --quiet --prefix=/opt/php --disable-all --disable-cgi \
      --disable-phpdbg ${ZTS:+--enable-zts --disable-zend-signals}
    make -s -j"$(nproc)" >/dev/null
    make -s install >/dev/null
  )
  export PATH="/opt/php/bin:$PATH"
else
  libc=bsdlibc
fi
if ! command -v cargo >/dev/null; then
  curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  . "$HOME/.cargo/env"
fi

case $(uname -s) in Darwin) os=darwin ;; *) os=linux ;; esac
case $(uname -m) in aarch64 | arm64) arch=arm64 ;; *) arch=x86_64 ;; esac
php_version=$(php -r 'echo PHP_MAJOR_VERSION, ".", PHP_MINOR_VERSION;')
ts=$(php -r 'echo PHP_ZTS ? "zts" : "nts";')

phpize
./configure --with-php-config="$(command -v php-config)"
make
php -n -d "extension=$PWD/modules/oxmark.so" -r 'exit(str_contains(oxmark_to_html("# ok"), "<h1") ? 0 : 1);'

mkdir -p dist
name="php_oxmark-${version}_php${php_version}-${arch}-${os}-${libc}-${ts}.zip"
zip -j "dist/$name" modules/oxmark.so LICENSE assets/themes/LICENSES.md
# The licenses of the embedded grammars, when the extension embeds them.
if [ -f assets/grammars/shiki-grammars.bin.NOTICE ]; then
  zip -j "dist/$name" assets/grammars/shiki-grammars.bin.NOTICE
fi
echo "Built dist/$name"
