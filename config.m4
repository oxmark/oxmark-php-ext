AC_PATH_PROG([CARGO], [cargo])
AS_IF([test -z "$CARGO"], [AC_MSG_ERROR([Cargo is required to build oxmark.])])

PHP_CONFIG=$(command -v "$PHP_CONFIG") ||
  AC_MSG_ERROR([Cannot resolve the selected php-config executable.])
AS_CASE([$PHP_CONFIG], [/*], [], [PHP_CONFIG="$ac_pwd/$PHP_CONFIG"])

dnl The PHP binary that runs the build script. Some builds report no usable
dnl path with --php-binary (Homebrew's ZTS PHP on macOS), so fall back to the
dnl php under its prefix, then to the one next to php-config.
AC_MSG_CHECKING([for the PHP binary of the selected php-config])
OXMARK_REPORTED_PHP=$("$PHP_CONFIG" --php-binary 2>/dev/null) || OXMARK_REPORTED_PHP=
PHP_EXECUTABLE=
for oxmark_php in "$OXMARK_REPORTED_PHP" \
  "$("$PHP_CONFIG" --prefix 2>/dev/null)/bin/php" \
  "$(dirname "$PHP_CONFIG")/php"; do
  AS_CASE([$oxmark_php], [/*], [
    AS_IF([test -z "$PHP_EXECUTABLE" && test -f "$oxmark_php" && test -x "$oxmark_php"],
      [PHP_EXECUTABLE=$oxmark_php])
  ])
done
AS_IF([test -z "$PHP_EXECUTABLE"],
  [AC_MSG_ERROR([Cannot find the PHP binary of $PHP_CONFIG (--php-binary reports "$OXMARK_REPORTED_PHP").])])
AC_MSG_RESULT([$PHP_EXECUTABLE])

AS_CASE([$host_os],
  [darwin*], [OXMARK_LIB_SUFFIX=dylib],
  [linux*], [OXMARK_LIB_SUFFIX=so],
  [AC_MSG_ERROR([Building oxmark with phpize requires Linux or macOS.])])

PHP_SUBST([CARGO])
PHP_SUBST([PHP_CONFIG])
PHP_SUBST([OXMARK_LIB_SUFFIX])
PHP_MODULES="$PHP_MODULES modules/oxmark.so"
PHP_ADD_MAKEFILE_FRAGMENT([$abs_srcdir/Makefile.frag], [$abs_srcdir], [$abs_builddir])
