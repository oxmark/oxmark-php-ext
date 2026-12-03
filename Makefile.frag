OXMARK_TARGET_DIR = $(top_builddir)/target/phpize
OXMARK_SOURCES = $(top_srcdir)/Cargo.toml $(top_srcdir)/Cargo.lock \
	$(wildcard $(top_srcdir)/.cargo/*.toml $(top_srcdir)/src/*.rs $(top_srcdir)/assets/themes/*.json $(top_srcdir)/assets/grammars/*.bin)

# PHP's default test recipe sources libtool metadata to get the module name.
PHP_TEST_SHARED_EXTENSIONS = -d extension=oxmark.so

modules/oxmark.so: Makefile $(OXMARK_SOURCES)
	cd "$(top_srcdir)" && PHP="$(PHP_EXECUTABLE)" PHP_CONFIG="$(PHP_CONFIG)" \
		"$(CARGO)" build --locked --release --target-dir "$(OXMARK_TARGET_DIR)"
	mkdir -p "$(@D)"
	cp "$(OXMARK_TARGET_DIR)/release/liboxmark_php_ext.$(OXMARK_LIB_SUFFIX)" "$@"

.PHONY: clean-oxmark-cargo

clean: clean-oxmark-cargo

clean-oxmark-cargo:
	rm -rf "$(OXMARK_TARGET_DIR)"
