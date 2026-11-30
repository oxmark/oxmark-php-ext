AC_PATH_PROG([CARGO], [cargo])
AS_IF([test -z "$CARGO"], [AC_MSG_ERROR([Cargo is required to build oxmark.])])

PHP_CONFIG=$(command -v "$PHP_CONFIG") ||
  AC_MSG_ERROR([Cannot resolve the selected php-config executable.])
AS_CASE([$PHP_CONFIG], [/*], [], [PHP_CONFIG="$ac_pwd/$PHP_CONFIG"])

PHP_EXECUTABLE=$("$PHP_CONFIG" --php-binary) ||
  AC_MSG_ERROR([Cannot get the PHP binary from the selected php-config.])
AS_CASE([$PHP_EXECUTABLE],
  [/*], [],
  [AC_MSG_ERROR([The selected php-config must report an absolute PHP binary path.])])
AS_IF([test ! -x "$PHP_EXECUTABLE"],
  [AC_MSG_ERROR([The PHP binary reported by php-config is not executable.])])

AS_CASE([$host_os],
  [darwin*], [OXMARK_LIB_SUFFIX=dylib],
  [linux*], [OXMARK_LIB_SUFFIX=so],
  [AC_MSG_ERROR([Building oxmark with phpize requires Linux or macOS.])])

PHP_SUBST([CARGO])
PHP_SUBST([PHP_CONFIG])
PHP_SUBST([OXMARK_LIB_SUFFIX])
PHP_MODULES="$PHP_MODULES modules/oxmark.so"
PHP_ADD_MAKEFILE_FRAGMENT([$abs_srcdir/Makefile.frag], [$abs_srcdir], [$abs_builddir])
