#!/bin/sh
# Builds modules/oxmark.so with phpize and packs it as a PIE pre-packaged
# binary: php_oxmark-{version}_php{X.Y}-{arch}-{os}-{libc}-{ts}.zip in dist/.
# {version} is the release tag as is (vX.Y.Z): PIE names the asset it looks
# for after the Composer pretty version, which is the tag itself.
# Runs in an official `php` image (Debian or Alpine) or on a macOS runner.
# usage: build-binary.sh <tag>
set -eu
version=$1

if [ -f /etc/alpine-release ]; then
  apk add --no-cache $PHPIZE_DEPS clang-dev curl zip
  libc=musl
  # A cdylib needs a dynamically linked C runtime on musl.
  export RUSTFLAGS="-C target-feature=-crt-static"
elif [ -f /etc/debian_version ]; then
  apt-get update -qq
  apt-get install -y -qq $PHPIZE_DEPS libclang-dev curl zip >/dev/null
  libc=glibc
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
