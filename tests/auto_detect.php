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

$grammars = [
    'detect-alpha' => '{"name":"detect-alpha","scopeName":"source.detectalpha","patterns":[{"include":"source.detectmiddle"}]}',
    'detect-middle' => '{"name":"detect-middle","scopeName":"source.detectmiddle","embeddedLangs":["detect-leaf"],"patterns":[{"include":"source.detectleaf"}]}',
    'detect-leaf' => '{"name":"detect-leaf","scopeName":"source.detectleaf","patterns":[{"match":"wake|pin","name":"keyword.control.detectleaf"}]}',
    'detect-beta' => '{"name":"detect-beta","scopeName":"source.detectbeta","patterns":[{"match":"BETA","name":"keyword.control.detectbeta"}]}',
    'detect-unused' => '{"name":"detect-unused","scopeName":"source.detectunused","patterns":[]}',
];
$catalog = [];
foreach ($grammars as $id => $json) {
    $catalog[$id] = ['sha256' => hash('sha256', $json)];
}
$catalog['detect-alpha']['aliases'] = ['alpha-alias'];
$catalog['detect-alpha']['dependencies'] = ['detect-middle'];
$catalog['detect-alpha']['detect'] = '\Awake(?: BETA)?\z';
$catalog['detect-beta']['detect'] = '(?i)\bbeta\b';
$catalog['detect-unused']['detect'] = '\bunrelated\b';
$wake = '<span style="color:#D73A49;--shiki-dark:#F97583">wake</span>';
$beta = '<span style="color:#D73A49;--shiki-dark:#F97583">BETA</span>';

$loaded = [];
$loadGrammar = static function (string $id) use ($grammars, &$loaded): string {
    $loaded[] = $id;
    return $grammars[$id];
};

$markdown = <<<'MARKDOWN'
```[example.demo]{1} title=sample
wake
```

> ```
> BETA
> ```
MARKDOWN;

$disabled = oxmark_to_html($markdown, $catalog, $loadGrammar);
expectNotContains($disabled, 'data-language=');
expectNotContains($disabled, $wake);
expectNotContains($disabled, $beta);
expectNotContains(oxmark_to_html($markdown), 'shiki-themes');
expectValueError(static fn () => oxmark_to_html($markdown, auto_detect: true), 'detection without a catalog');

$fallbackMarkdown = <<<'MARKDOWN'
```
wake BETA
```

```
<tag>
```

```unregistered
wake
```

```text
BETA
```

    wake indented
MARKDOWN;
$fallback = oxmark_to_html($fallbackMarkdown, $catalog, $loadGrammar, auto_detect: true);
expectContains($fallback, 'wake BETA');
expectContains($fallback, '&lt;tag&gt;');
expectContains($fallback, 'data-language="unregistered"');
expectContains($fallback, 'data-language="text"');
expectContains($fallback, 'wake indented');
expectNotContains($fallback, 'data-language="detect-');
expectNotContains($fallback, $wake);
expectNotContains($fallback, $beta);

$invalidCatalog = $catalog;
$invalidCatalog['detect-unused']['detect'] = '[';
expectNotContains(oxmark_to_html($markdown, $invalidCatalog, $loadGrammar), 'data-language=');
expectValueError(
    static fn () => oxmark_to_html($markdown, $invalidCatalog, $loadGrammar, auto_detect: true),
    'an invalid detection pattern',
);
$legacyCatalog = $catalog;
$legacyCatalog['detect-unused']['detect'] = null;
expectNotContains(oxmark_to_html($markdown, $legacyCatalog, $loadGrammar), 'data-language=');
expectValueError(
    static fn () => oxmark_to_html($markdown, $legacyCatalog, $loadGrammar, auto_detect: true),
    'non-string detection metadata',
);
expectLoads($loaded, []);
echo "PASS detection fallback and opt-in\n";

$highlighted = oxmark_to_html($markdown, $catalog, $loadGrammar, auto_detect: true);
expectContains($highlighted, 'data-language="detect-alpha"');
expectContains($highlighted, 'data-filename="example.demo"');
expectContains($highlighted, 'data-highlights="[1]"');
expectContains($highlighted, 'data-meta="title=sample"');
expectContains($highlighted, '<span class="line highlight" style="display: inline-block">');
expectContains($highlighted, $wake);
expectContains($highlighted, '<blockquote>');
expectContains($highlighted, 'data-language="detect-beta"');
expectContains($highlighted, $beta);
expectLoads($loaded, ['detect-alpha', 'detect-middle', 'detect-leaf', 'detect-beta']);

$loaded = [];
$explicit = oxmark_to_html(
    "```alpha-alias\npin BETA\n```",
    array_reverse($catalog, true),
    $loadGrammar,
    auto_detect: true,
);
expectContains($explicit, 'data-language="alpha-alias"');
expectContains($explicit, '<span style="color:#D73A49;--shiki-dark:#F97583">pin</span>');
expectNotContains($explicit, $beta);
expectNotContains(oxmark_to_html($markdown, $legacyCatalog, $loadGrammar, auto_detect: false), 'data-language=');
expectContains(oxmark_to_html("```alpha-alias\npin\n```", $legacyCatalog, $loadGrammar), 'color:#D73A49');
expectLoads($loaded, []);
echo "PASS multi-language detection and lazy dependencies\n";
