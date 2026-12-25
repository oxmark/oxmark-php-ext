<?php

declare(strict_types=1);

function expectContains(string $html, string $expected): void
{
    if (!str_contains($html, $expected)) {
        throw new RuntimeException("Expected HTML to contain {$expected}\nActual HTML:\n{$html}");
    }
}

function expectNotContains(string $html, string $unexpected): void
{
    if (str_contains($html, $unexpected)) {
        throw new RuntimeException("Unexpected HTML fragment {$unexpected}\nActual HTML:\n{$html}");
    }
}

function expectLoads(array $actual, array $expected): void
{
    sort($actual);
    sort($expected);
    if ($actual !== $expected) {
        throw new RuntimeException('Expected loader calls [' . implode(', ', $expected)
            . '] but received [' . implode(', ', $actual) . ']');
    }
}

function expectValueError(callable $render, string $description): void
{
    try {
        $render();
    } catch (ValueError) {
        return;
    }
    throw new RuntimeException("Expected ValueError for {$description}");
}

$comark = oxmark_to_html(<<<'MARKDOWN'
::alert{type="info"}
Be **careful**.
::
MARKDOWN);
expectContains($comark, '<alert type="info">Be <strong>careful</strong>.</alert>');
echo "PASS Comark\n";

$mermaidMarkdown = <<<'MARKDOWN'
```mermaid
flowchart LR
  A[Start] --> B{Done?}
```
MARKDOWN;
$mermaid = oxmark_to_html($mermaidMarkdown);
expectContains($mermaid, '<div class="mermaid"');
expectContains($mermaid, '<svg ');
expectContains($mermaid, '>Start<');
expectContains($mermaid, '>Done?<');
expectContains($mermaid, '</svg></div>');
if ($mermaid !== oxmark_to_html($mermaidMarkdown)) {
    fwrite(STDERR, "FAIL Mermaid output is not deterministic\n");
    exit(1);
}
expectContains($mermaid, 'id="oxmark-' . substr(hash('sha256', $mermaidMarkdown), 0, 12) . '-0"');
echo "PASS Mermaid\n";

expectValueError(static fn () => oxmark_to_html("\xFF"), 'invalid UTF-8');
echo "PASS invalid UTF-8\n";

$typescriptMarkdown = <<<'MARKDOWN'
```ts
const user: string = "Ada";
```
MARKDOWN;
$plain = oxmark_to_html($typescriptMarkdown);
expectContains($plain, 'data-language="ts"');
expectContains($plain, 'const user: string');
expectNotContains($plain, 'class="shiki');
echo "PASS no-catalog rendering\n";

$fixtureDirectory = getenv('OXLIGHT_GRAMMAR_FIXTURES') ?: __DIR__ . '/../../oxlight/tests/fixtures/langs';
$catalog = [];
foreach (['css', 'html', 'javascript', 'rust', 'typescript'] as $id) {
    $catalog[$id] = ['sha256' => hash_file('sha256', "{$fixtureDirectory}/{$id}.json")];
}
$catalog['typescript']['aliases'] = ['ts', 'mts'];
$catalog['rust']['aliases'] = ['rs'];

$loaded = [];
$loadFixture = static function (string $id) use ($fixtureDirectory, &$loaded): string {
    $loaded[] = $id;
    return file_get_contents("{$fixtureDirectory}/{$id}.json");
};
$unexpectedLoader = static function (string $id): never {
    throw new RuntimeException("Unexpected loader call for {$id}");
};

$unknown = oxmark_to_html("```unregistered\n<tag>\n```", $catalog, $loadFixture);
expectContains($unknown, '&lt;tag&gt;');
expectNotContains($unknown, 'shiki-themes');
oxmark_to_html('Plain Markdown and `inline code`.', $catalog, $loadFixture);
oxmark_to_html($mermaidMarkdown, $catalog, $loadFixture);
expectLoads($loaded, []);

$shiki = oxmark_to_html($typescriptMarkdown, $catalog, $loadFixture);
expectContains($shiki, 'class="shiki shiki-themes github-light github-dark');
expectContains($shiki, '<span style="color:#D73A49;--shiki-dark:#F97583">const</span>');
expectLoads($loaded, ['typescript']);

$anotherAlias = oxmark_to_html(
    markdown: str_replace('```ts', '```mts', $typescriptMarkdown),
    catalog: array_reverse($catalog, true),
    load_grammar: $unexpectedLoader,
);
expectContains($anotherAlias, '<span style="color:#D73A49;--shiki-dark:#F97583">const</span>');
$omittedAlias = oxmark_to_html(str_replace('```ts', '```cts', $typescriptMarkdown), $catalog, $unexpectedLoader);
expectNotContains($omittedAlias, 'shiki-themes');

$htmlMarkdown = <<<'MARKDOWN'
```html[example.html]{1}
<style>a { color: red }</style>
<script>let a = 1 < 2</script>
```
MARKDOWN;
$html = oxmark_to_html($htmlMarkdown, $catalog, $loadFixture);
expectContains($html, 'data-language="html" data-filename="example.html" data-highlights="[1]"');
expectContains($html, '<span class="line highlight">');
expectContains($html, '<span style="color:#005CC5;--shiki-dark:#79B8FF">color</span>');
expectContains($html, '<span style="color:#D73A49;--shiki-dark:#F97583">let</span>');
expectLoads($loaded, ['css', 'html', 'javascript', 'typescript']);

$rust = oxmark_to_html('> Run `fn main() {}`{language=rs}.', $catalog, $loadFixture);
expectContains($rust, '<blockquote>');
expectContains($rust, '<code language="rs" class="shiki shiki-themes github-light github-dark dark:github-dark">');
expectContains($rust, '<span style="color:#D73A49;--shiki-dark:#F97583">fn</span>');
expectLoads($loaded, ['css', 'html', 'javascript', 'rust', 'typescript']);

if (oxmark_to_html($htmlMarkdown, $catalog, $unexpectedLoader) !== $html) {
    throw new RuntimeException('Expected HTML highlighting to stay identical across renders');
}
echo "PASS lazy catalog highlighting\n";

// A catalog seen before is recognized without parsing it again, but a
// changed one never reuses what was built from the old one.
$changedDigest = $catalog;
$changedDigest['typescript']['sha256'] = hash('sha256', 'changed');
expectValueError(
    static fn () => oxmark_to_html($typescriptMarkdown, $changedDigest, $loadFixture),
    'a changed grammar digest',
);
$changedAliases = $catalog;
$changedAliases['typescript']['aliases'][] = 'cts';
$loaded = [];
$cts = oxmark_to_html(str_replace('```ts', '```cts', $typescriptMarkdown), $changedAliases, $loadFixture);
expectContains($cts, '<span style="color:#D73A49;--shiki-dark:#F97583">const</span>');
expectLoads($loaded, ['typescript']);
// The process keeps a bounded number of catalogs.
for ($i = 0; $i < 20; $i++) {
    $other = $catalog;
    $other['rust']['aliases'] = ["rs{$i}"];
    oxmark_to_html('Plain Markdown.', $other, $unexpectedLoader);
}
$loaded = [];
oxmark_to_html($typescriptMarkdown, $catalog, $loadFixture);
expectLoads($loaded, ['typescript']);
echo "PASS catalog cache\n";

// Past 64 loaded grammars, the process forgets them after the render.
$many = [];
for ($i = 0; $i < 65; $i++) {
    $many["many-{$i}"] = '{"name":"many-' . $i . '","scopeName":"source.many' . $i . '","patterns":[]}';
}
$manyCatalog = array_map(static fn (string $json): array => ['sha256' => hash('sha256', $json)], $many);
$loadMany = static function (string $id) use ($many, &$loaded): string {
    $loaded[] = $id;
    return $many[$id];
};
$fences = array_map(static fn (string $id): string => "```{$id}\nx\n```\n", array_keys($many));
$loaded = [];
oxmark_to_html(implode("\n", array_slice($fences, 0, 64)), $manyCatalog, $loadMany);
oxmark_to_html($fences[0], $manyCatalog, $unexpectedLoader);
oxmark_to_html($fences[64], $manyCatalog, $loadMany);
expectLoads($loaded, array_keys($many));
$loaded = [];
oxmark_to_html($fences[0], $manyCatalog, $loadMany);
expectLoads($loaded, ['many-0']);
echo "PASS grammar limit\n";

// Without sanitizing, a script component is rendered, and so is its code.
$freshCatalog = $catalog;
$freshCatalog['typescript']['aliases'][] = 'unsanitized';
$unsanitized = oxmark_render("::script\n```ts\nconst a = 1\n```\n::\n", [
    'sanitize' => false,
    'catalog' => $freshCatalog,
    'load_grammar' => $loadFixture,
]);
expectContains($unsanitized['html'], '<span style="color:#D73A49;--shiki-dark:#F97583">const</span>');
echo "PASS unsanitized code\n";

$synthetic = [
    'catalog-root' => '{"name":"catalog-root","scopeName":"source.catalogroot","patterns":[{"include":"source.catalogmiddle"}]}',
    'catalog-middle' => '{"name":"catalog-middle","scopeName":"source.catalogmiddle","embeddedLangs":["catalog-leaf"],"patterns":[{"include":"source.catalogleaf"}]}',
    'catalog-leaf' => '{"name":"catalog-leaf","scopeName":"source.catalogleaf","patterns":[{"match":"wake","name":"keyword.control.catalogleaf"}]}',
];
$externalCatalog = [];
foreach ($synthetic as $id => $json) {
    $externalCatalog[$id] = ['sha256' => hash('sha256', $json)];
}
$externalCatalog['catalog-root']['aliases'] = ['catalog-demo'];
$externalCatalog['catalog-root']['dependencies'] = ['catalog-middle'];

$externalMarkdown = "```catalog-demo\nwake sleep\n```";
$wake = '<span style="color:#D73A49;--shiki-dark:#F97583">wake</span>';
$sleep = '<span style="color:#D73A49;--shiki-dark:#F97583">sleep</span>';
$loaded = [];
$first = oxmark_to_html($externalMarkdown, $externalCatalog, static function (string $id) use ($synthetic, &$loaded): string {
    $loaded[] = $id;
    return $synthetic[$id];
});
expectContains($first, $wake);
expectNotContains($first, $sleep);
expectLoads($loaded, ['catalog-root', 'catalog-middle', 'catalog-leaf']);

$alternateGrammars = $synthetic;
$alternateGrammars['catalog-leaf'] = str_replace('wake', 'sleep', $synthetic['catalog-leaf']);
$alternateCatalog = $externalCatalog;
$alternateCatalog['catalog-leaf']['sha256'] = hash('sha256', $alternateGrammars['catalog-leaf']);
$failure = new RuntimeException('Synthetic grammar temporarily unavailable');
try {
    oxmark_to_html($externalMarkdown, $alternateCatalog, static function (string $id) use ($alternateGrammars, $failure): string {
        if ($id === 'catalog-leaf') {
            throw $failure;
        }
        return $alternateGrammars[$id];
    });
    throw new RuntimeException('Expected the loader exception to propagate');
} catch (RuntimeException $error) {
    if ($error !== $failure) {
        throw $error;
    }
}

$alternate = oxmark_to_html($externalMarkdown, $alternateCatalog, static function (string $id) use ($alternateGrammars, $alternateCatalog, $unexpectedLoader): string {
    if ($id === 'catalog-leaf') {
        expectContains(oxmark_to_html('Reentrant **Markdown**.', $alternateCatalog, $unexpectedLoader), '<strong>Markdown</strong>');
    }
    return $alternateGrammars[$id];
});
expectContains($alternate, $sleep);
expectNotContains($alternate, $wake);
expectContains(oxmark_to_html($externalMarkdown, $externalCatalog, $unexpectedLoader), $wake);
expectContains(oxmark_to_html($externalMarkdown, $alternateCatalog, $unexpectedLoader), $sleep);

expectValueError(static fn () => oxmark_to_html('Plain Markdown.', $catalog), 'a catalog without a loader');
expectValueError(static fn () => oxmark_to_html('Plain Markdown.', null, $unexpectedLoader), 'a loader without a catalog');
expectValueError(static fn () => oxmark_to_html('Plain Markdown.', ['typescript' => []], $unexpectedLoader), 'missing SHA-256');

$wrongDigest = $alternateCatalog;
$wrongDigest['catalog-leaf']['sha256'] = str_repeat('0', 64);
$loadSynthetic = static fn (string $id): string => $synthetic[$id];
expectValueError(static fn () => oxmark_to_html($externalMarkdown, $wrongDigest, $loadSynthetic), 'incorrect grammar SHA-256');
$missingDependency = $externalCatalog;
unset($missingDependency['catalog-leaf']);
expectValueError(static fn () => oxmark_to_html($externalMarkdown, $missingDependency, $loadSynthetic), 'missing embedded dependency');
$reservedAlias = $externalCatalog;
$reservedAlias['catalog-root']['aliases'][] = 'text';
expectValueError(static fn () => oxmark_to_html($externalMarkdown, $reservedAlias, $loadSynthetic), 'reserved text alias');

$shadow = str_replace('catalog-leaf', 'catalog-shadow', $alternateGrammars['catalog-leaf']);
$collisionCatalog = $externalCatalog;
$collisionCatalog['catalog-shadow'] = ['sha256' => hash('sha256', $shadow)];
$loadCollision = static fn (string $id): string => $id === 'catalog-shadow' ? $shadow : $synthetic[$id];
expectContains(oxmark_to_html($externalMarkdown, $collisionCatalog, $loadCollision), $wake);
expectValueError(
    static fn () => oxmark_to_html("```catalog-shadow\nsleep\n```", $collisionCatalog, $loadCollision),
    'duplicate TextMate scope',
);
expectContains(oxmark_to_html($externalMarkdown, $collisionCatalog, $unexpectedLoader), $wake);

$mermaidGrammar = str_replace(['catalog-leaf', 'catalogleaf'], 'mermaid', $synthetic['catalog-leaf']);
$mermaidCatalog = ['mermaid' => ['sha256' => hash('sha256', $mermaidGrammar)]];
expectContains(oxmark_to_html($mermaidMarkdown, $mermaidCatalog, $unexpectedLoader), '<svg ');
$malformedDiagram = "```mermaid\nwake\n```";
$highlightedFallback = oxmark_to_html($malformedDiagram, $mermaidCatalog, static fn (string $id): string => $mermaidGrammar);
expectContains($highlightedFallback, $wake);
expectContains(oxmark_to_html($malformedDiagram, $mermaidCatalog, $unexpectedLoader), $wake);
// A Mermaid component is never highlighted, so its grammar is not loaded.
$componentCatalog = ['mermaid' => $mermaidCatalog['mermaid'] + ['aliases' => ['mmd']]];
$component = oxmark_render($malformedDiagram, [
    'mermaid' => 'component',
    'catalog' => $componentCatalog,
    'load_grammar' => $unexpectedLoader,
]);
expectContains($component['html'], '<mermaid ');
echo "PASS catalog isolation and retry\n";

if (!str_contains(oxmark_to_html('# Null arguments', null, null, false), '<h1')) {
    fwrite(STDERR, "FAIL explicit null catalog and loader\n");
    exit(1);
}
echo "PASS explicit null arguments\n";
