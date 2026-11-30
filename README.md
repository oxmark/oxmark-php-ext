# oxmark-php-ext

`oxmark_to_html(string $markdown, ?array $catalog = null, ?callable $load_grammar = null, bool $auto_detect = false): string` renders UTF-8 Comark Markdown with Oxmark's default sanitization and inline Mermaid SVG. Pass a catalog and a loader together to enable syntax highlighting with the embedded GitHub light and dark themes. Invalid UTF-8 throws `ValueError`.

## Build and verify

Place `oxmark-php-ext` beside local checkouts of `oxmark`, `oxlight`, and `oxmaid`. The build uses all three local sources. Install Rust, a C compiler, libclang, and the development headers and `php-config` for the PHP installation that will load the module.

```sh
PHP="$(command -v php)" PHP_CONFIG="$(command -v php-config)" cargo build --locked --release
php -n -d "extension=$PWD/target/release/liboxmark_php.dylib" tests/smoke.php
php -n -d "extension=$PWD/target/release/liboxmark_php.dylib" tests/auto_detect.php
```

On Linux, the library filename is `liboxmark_php.so`. If bindgen cannot find libclang, set `LIBCLANG_PATH` to the directory containing the shared library.

## Composer grammar catalog

The PHP library can generate a catalog when it packages its assets. Use canonical Shiki registration names as the array keys, with a unique TextMate scope per registration. Each entry has these fields.

| Field | Value |
| --- | --- |
| `sha256` | The 64-character hexadecimal SHA-256 of the exact grammar JSON bytes. |
| `aliases` | Optional list of alternative names. Aliases in this list are used for both Markdown and dependency lookup. |
| `detect` | Optional Rust regex matching code written in this language. Used when auto-detection is enabled. |
| `dependencies` | Optional ordered list of additional registrations a language requires, such as grammar injections. The extension also follows `embeddedLangs` in the grammar JSON. Include all required registrations in the catalog. |

```php
$catalog = require __DIR__ . '/grammar-catalog.php';
$html = oxmark_to_html($markdown, $catalog, static function (string $name): string {
    $json = file_get_contents(__DIR__ . '/grammars/' . $name . '.json');
    if ($json === false) {
        throw new RuntimeException("Could not read grammar {$name}");
    }
    return $json;
});
```

The loader receives a canonical name and returns one Shiki registration object as UTF-8 JSON. The extension calls it only for grammars used by the document and their missing dependencies. Equivalent catalogs reuse loaded registrations within a PHP process. Unknown languages render as code blocks. The names `text`, `txt`, `plain`, and `plaintext` are reserved for plain text. The extension verifies each asset against its digest and reports a `ValueError` for invalid catalog entries or missing dependencies. Exceptions from the loader propagate to the caller.

## Auto-detect unlabeled fences

Enable detection by supplying `auto_detect: true`. Add a `detect` pattern for each language the library should infer.

```php
$catalog['rust']['detect'] = '(?m)^\s*(?:pub\s+)?fn\s+[A-Za-z_]\w*\s*\(';
$html = oxmark_to_html($markdown, $catalog, $loadGrammar, auto_detect: true);
```

Use regex syntax without PHP delimiters. Patterns see the code as rendered, with the fence and final newline removed. Each nonblank unlabeled fence is inferred when exactly one catalog entry matches. Fences with zero or multiple matches render as plain code. Explicit labels, including aliases, take precedence. Matching uses catalog metadata, and the loader only fetches matched grammars and their missing dependencies.
Names beginning with `mermaid` are reserved for explicit Mermaid fences.
