<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/oxmark/oxmark-php-ext/main/.github/assets/banner-dark.png">
    <img alt="oxmark-php-ext" src="https://raw.githubusercontent.com/oxmark/oxmark-php-ext/main/.github/assets/banner-light.png" width="100%">
  </picture>
</h1>

`oxmark_to_html(string $markdown, ?array $catalog = null, ?callable $load_grammar = null, bool $auto_detect = false): string` renders UTF-8 Comark Markdown with Oxmark's default sanitization and inline Mermaid SVG. Pass a catalog and a loader together to enable syntax highlighting with the embedded GitHub light and dark themes. Invalid UTF-8 throws `ValueError`.

**Documentation:** [oxmark.org](https://oxmark.org/php/extension). Most applications use it through the Composer library [`oxmark/oxmark`](https://oxmark.org/php/library).

## Performance

**Against PHP Markdown libraries.** On 214 real-world READMEs (899 KB), the
extension renders GitHub Flavored Markdown **29 times faster than
league/commonmark** and **8 times faster than Parsedown**, and a short
document 55 and 8 times faster. Extension 0.4.0, PHP 8.3 with OPcache and
the tracing JIT on for every engine, median of the runs, same machine (4 vCPU
cloud container), 2026-12-12:

| Input | oxmark, GFM preset | oxmark, Comark defaults | league/commonmark 2.10, GFM | league/commonmark 2.10, CommonMark | Parsedown 1.8 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 214 READMEs, 899 KB | 9.7 ms | 11.8 ms | 285 ms | 253 ms | 75 ms |
| Short document (143 bytes) ×1000 | 3.7 ms | 4.2 ms | 207 ms | 193 ms | 30 ms |

The engines do different work: Comark defaults add components, attributes,
heading ids and sanitization, and Parsedown follows neither CommonMark nor
GFM, so its HTML differs on many documents. Neither PHP library highlights
code or renders Mermaid; the extension does both natively.

**Gains of oxlight 0.2.0** (oxlight #33 to #37, with ferroni in place of
Oniguruma), from the extension built on oxlight 0.1.3 to the same extension
built on oxlight 0.2.0. The HTML is identical:

| Input | oxlight 0.1.3 | oxlight 0.2.0 | Change |
| --- | ---: | ---: | ---: |
| Markdown with 228 KB of Rust code, highlighted (`oxmark_render`) | 152 ms | 50 ms | **×3.0** |
| 214 READMEs, Comark defaults | 12.4 ms | 11.8 ms | noise (no code) |
| Markdown with seven Mermaid diagrams | 9.4 ms | 9.4 ms | ±0% |

**Gains of the 2026-12-08 optimizations** (earlier host and READMEs, 964 KB), from the 0.2.0 extension on the
cores before that day to `main` on the cores after it (oxmark #25, #27, #28,
oxlight #23, #25, #26, oxmaid #73, and #10 here). The HTML is identical:

| Input | Before | After | Change |
| --- | ---: | ---: | ---: |
| 232 READMEs, Comark defaults | 13.0 ms | 9.9 ms | −24% |
| 232 READMEs, GFM preset | 10.0 ms | 9.2 ms | −7% |
| Short document ×1000 | 3.7 ms | 3.0 ms | −21% |
| Markdown with 220 KB of Rust code, highlighted (`oxmark_render`) | 348 ms | 103 ms | **×3.4** |
| Markdown with seven Mermaid diagrams | 9.1 ms | 7.5 ms | −18% |

Only #10 (the Markdown is hashed for Mermaid ids only when it may hold a
diagram) is in the extension itself; the rest comes from oxmark, oxlight and
oxmaid.

### Reproduce

`benchmarks/bench.php` times one engine on one file, and
`benchmarks/compare.sh` alternates two builds of the extension. The input
files are those of oxmark's `scripts/stack_comparison` (see its
`docs/performance.md`, "Whole-stack comparison"); the Mermaid document is
oxmaid's `examples/diagrams/*.mmd`, each in a `mermaid` fence under its own
heading. To build the "after" side against unreleased cores, add a
`[patch.crates-io]` section to `Cargo.toml` pointing `oxmark`, `oxlight` and
`oxmaid` at local checkouts. A patch only applies to a compatible version: the
oxlight 0.2.0 column was built with a checkout of oxlight `73efe10`, the same
code as 0.2.0 before its version bump.

```sh
(cd benchmarks && composer install)
php -d opcache.enable_cli=1 -d opcache.jit=tracing -d opcache.jit_buffer_size=64M \
    -d extension=target/release/liboxmark_php_ext.so benchmarks/bench.php ext-gfm readmes.md 9
php -d opcache.enable_cli=1 -d opcache.jit=tracing -d opcache.jit_buffer_size=64M \
    benchmarks/bench.php league-gfm readmes.md 5
benchmarks/compare.sh before.so after.so ext-hl code.md 5
```

## Options, frontmatter and headings

`oxmark_render(string $markdown, ?array $options = null): array` returns `['html' => string, 'frontmatter' => ?string, 'headings' => list<array{level: int, id: ?string, text: string}>, 'css' => ?string]`. `frontmatter` is the YAML frontmatter as JSON (decode it with `json_decode`), or `null`; `headings` lists the top-level headings for a table of contents; `css` is the stylesheet of the `style-to-class` transformer, or `null` when it is off. It renders the same HTML as `oxmark_to_html()`, except that code blocks are highlighted out of the box with the grammars embedded in the extension.

| Option | Values | Default |
| --- | --- | --- |
| `preset` | `"comark"`, `"gfm"`, `"commonmark"`: the syntax extensions to start from | `"comark"` |
| `tables`, `strikethrough`, `tasklists`, `autolinks`, `heading_ids`, `nested_heading_ids`, `footnotes`, `components`, `attributes`, `frontmatter`, `alerts`, `html` | `bool`: turn one syntax extension on or off | from the preset; `footnotes` and `nested_heading_ids` are off in `"comark"` |
| `style` | `"comark"` or `"commonmark"` HTML | `"comark"` |
| `raw_html` | `"escape"`, `"omit"` or `"allow"` raw HTML, when `html` is off | `"escape"` |
| `sanitize`, `tagfilter`, `unwrap` | `bool` | `true` |
| `dangerous_urls` | `bool`: keep `javascript:` and similar URLs | `false` |
| `mermaid` | `"svg"` (inline SVG), `"component"` (Comark's `<mermaid>` element) or `"off"` (code block) | `"svg"` |
| `id_prefix` | Prefix of the Mermaid SVG ids, 1 to 64 ASCII letters, digits, `-` or `_` | derived from the Markdown |
| `highlight` | `bool`: highlight code blocks with the embedded grammars when no catalog is given | `true` |
| `catalog`, `load_grammar`, `auto_detect` | Syntax highlighting from your own grammars, as for `oxmark_to_html()`; they replace the embedded ones | none |
| `transformers` | `list<string>`: Shiki line transformers applied to highlighted code blocks, by their `@shikijs/transformers` name, such as `"notation-diff"` (see below) | `[]` |

Unknown options and wrong types throw `ValueError`. Only turn off `sanitize`, or turn on `dangerous_urls` or `raw_html: "allow"`, for trusted Markdown.

```php
$page = oxmark_render($markdown, ['footnotes' => true, 'id_prefix' => 'post-42']);
$data = $page['frontmatter'] === null ? [] : json_decode($page['frontmatter'], true);
```

### Code annotations

Shiki's notation comments mark lines of highlighted code blocks, as in Comark with `@shikijs/transformers`. They are off by default, as in Comark: list the transformers to apply.

```php
$html = oxmark_render($markdown, ['transformers' => [
    'notation-diff',        // // [!code ++] and // [!code --]
    'notation-highlight',   // // [!code highlight], // [!code hl:3]
    'notation-focus',       // // [!code focus]
    'notation-error-level', // // [!code error], warning, info
]])['html'];
```

The comments are removed and the lines get Shiki's classes (`line diff add`, `line highlighted`, `line focused`, `line highlighted error`...), and the `<pre>` gets `has-diff`, `has-highlighted` or `has-focused`. Style them as the [Shiki documentation](https://shiki.style/packages/transformers) shows. Inline code is not transformed. All 14 transformers of `@shikijs/transformers` are available, with or without the `@shikijs/transformers:` prefix:

| Name | Effect |
| --- | --- |
| `notation-diff` | `[!code ++]`, `[!code --]` |
| `notation-highlight` | `[!code highlight]`, `[!code hl:3]` |
| `notation-highlight-word` | `[!code word:name]` wraps the word in `highlighted-word` |
| `notation-focus` | `[!code focus]` |
| `notation-error-level` | `[!code error]`, `[!code warning]`, `[!code info]` |
| `meta-highlight` | lines listed in the info string, such as `lines={1,3}`; Comark's own `{1,3}` after the language works without it |
| `meta-word-highlight` | words listed in the info string, such as `/name/` |
| `render-whitespace` | `space` and `tab` spans for whitespace |
| `render-indent-guides` | `indent` spans for indentation |
| `render-line-number` | a `line-number` span at the start of each line |
| `remove-comments` | removes comments |
| `remove-line-break` | joins the lines |
| `remove-notation-escape` | turns `[\!code` back into `[!code` |
| `style-to-class` | `__shiki_` classes instead of inline styles, their CSS in the `css` entry of the result |

`style-to-class` names each class after its style, so the names are stable. The highlighter remembers the classes from one render to the next, so `css` can hold the rules of classes made earlier in the same PHP process, a superset of what the page needs.

### Embedded grammars

The extension embeds Shiki's grammars (`tm-grammars` 1.31.0, about 250 languages and their aliases, 1.3 MB) and the GitHub light and dark themes. A grammar is decompressed and compiled the first time a document uses it, then reused by the next renders of the same PHP process. Past 64 loaded grammars, the process drops them all after the render and starts again, so that documents naming many languages cannot fill its memory. The same limit applies to your own catalogs. Unknown languages render as plain code blocks. The grammars keep their upstream licenses, listed in [`assets/grammars/shiki-grammars.bin.NOTICE`](assets/grammars/shiki-grammars.bin.NOTICE). The pack is generated by Oxlight's `scripts/fixtures/bundle-grammars.mjs`.

Diagrams are drawn like Mermaid 13, whose default theme has the Neo look. Set another theme in the diagram, for example `theme: classic` under `config:` in its front matter for the default theme of Mermaid 12.

Mermaid SVG ids are derived from the Markdown, so the same document always renders the same HTML. Pass `id_prefix` when the same document appears twice on a page.

## Install with PIE

```sh
pie install oxmark/oxmark-php-ext
php --ri oxmark
```

Each release ships prebuilt binaries for PHP 8.4, 8.5 and 8.6, NTS and ZTS, on Linux x86_64 and arm64 (glibc and musl) and macOS arm64. PIE downloads the one that matches your PHP, so no toolchain is needed. The glibc binaries need glibc 2.28 or later: RHEL 8, Debian 11, Ubuntu 20.04, Amazon Linux 2023 and newer.

On other platforms, PIE builds from source for PHP 8.4, 8.5, and 8.6 on Linux and macOS. Install Rust and Cargo, a C toolchain, libclang, and the PHP build tools for your target PHP, including `phpize`, `php-config`, Autoconf, Make, and libtool. Cargo fetches the locked Rust dependencies. The source includes the default themes under [their upstream licenses](assets/themes/LICENSES.md).

## Build and verify from source

```sh
phpize
./configure --with-php-config="$(command -v php-config)"
make
NO_INTERACTION=1 make test TESTS=tests/
```

The build picks PHP through the selected `php-config`. Set `LIBCLANG_PATH` to the directory containing libclang if bindgen cannot find it. `make test` runs the `.phpt` tests in `tests/`. The Shiki smoke test reads grammars from `OXLIGHT_GRAMMAR_FIXTURES`, the `tests/fixtures/langs` directory of an Oxlight checkout, and defaults to a sibling `oxlight` checkout.

In a Docker build using the official PHP image, install the build tools, unpack the extension source to `/usr/src/php/ext/oxmark`, then run `docker-php-ext-install oxmark`.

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

The loader receives a canonical name and returns one Shiki registration object as UTF-8 JSON. The extension calls it only for grammars used by the document and their missing dependencies. Equivalent catalogs reuse loaded registrations within a PHP process, up to the limit of 64 described above. The extension remembers the last 16 catalogs it was given, so passing the same catalog again costs a quick comparison instead of a full parse. Unknown languages render as code blocks. The names `text`, `txt`, `plain`, and `plaintext` are reserved for plain text. The extension verifies each asset against its digest and reports a `ValueError` for invalid catalog entries or missing dependencies. Exceptions from the loader propagate to the caller.

## Auto-detect unlabeled fences

Enable detection by supplying `auto_detect: true`. Add a `detect` pattern for each language the library should infer.

```php
$catalog['rust']['detect'] = '(?m)^\s*(?:pub\s+)?fn\s+[A-Za-z_]\w*\s*\(';
$html = oxmark_to_html($markdown, $catalog, $loadGrammar, auto_detect: true);
```

Use regex syntax without PHP delimiters. Patterns see the code as rendered, with the fence and final newline removed. Each nonblank unlabeled fence is inferred when exactly one catalog entry matches. Fences with zero or multiple matches render as plain code. Explicit labels, including aliases, take precedence. Matching uses catalog metadata, and the loader only fetches matched grammars and their missing dependencies.
Names beginning with `mermaid` are reserved for explicit Mermaid fences.

---

Oxmark is maintained by [Cigalis](https://cigalis.fr).
