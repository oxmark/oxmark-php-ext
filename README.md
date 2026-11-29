# oxmark-php

`oxmark_to_html(string $markdown): string` renders UTF-8 Comark Markdown in PHP using the Rust Oxmark parser. It enables Oxmark's default sanitization, Shiki-compatible highlighting, and inline Mermaid SVG. Invalid UTF-8 throws `ValueError`.

## Build and verify

Place `oxmark-php` beside local checkouts of `oxmark`, `oxlight`, and `oxmaid`. The build uses all three local sources. Install Rust, a C compiler, libclang, and the development headers and `php-config` for the PHP installation that will load the module.

```sh
PHP="$(command -v php)" PHP_CONFIG="$(command -v php-config)" cargo build --locked --release
php -n -d "extension=$PWD/target/release/liboxmark_php.dylib" tests/smoke.php
```

On Linux, the library filename is `liboxmark_php.so`. If bindgen cannot find libclang, set `LIBCLANG_PATH` to the directory containing the shared library.

## Rendering defaults

The build embeds the GitHub light and dark themes and the CSS, HTML, Java, JavaScript, JSON, PHP, Rust, SQL, TypeScript, and XML grammars from the local Oxlight checkout. Each PHP process loads a grammar and its dependencies when Markdown first needs them, then reuses those registrations across renders. See [Oxlight's fixture licenses](https://github.com/oxmark/oxlight/blob/main/tests/fixtures/LICENSES.md) for asset provenance.

Fences with an unbundled language or a Mermaid diagram that Oxmaid cannot parse fall back to code blocks.
