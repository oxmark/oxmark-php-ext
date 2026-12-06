<?php

declare(strict_types=1);

function check(bool $ok, string $what): void
{
    if (!$ok) {
        fwrite(STDERR, "FAIL {$what}\n");
        exit(1);
    }
}

function expectValueError(callable $render, string $contains): void
{
    try {
        $render();
    } catch (ValueError $error) {
        check(str_contains($error->getMessage(), $contains), "message for {$contains}: {$error->getMessage()}");
        return;
    }
    check(false, "ValueError for {$contains}");
}

$markdown = <<<'MARKDOWN'
---
title: Hello
tags: [a, b]
---

# Title

Text with a footnote[^1] and <b>html</b>.

## Getting *started* {#start}

[^1]: The note.
MARKDOWN;

$result = oxmark_render($markdown);
check(is_array($result), 'array result');
check(json_decode($result['frontmatter'], true) === ['title' => 'Hello', 'tags' => ['a', 'b']], 'frontmatter');
check($result['headings'] === [
    ['level' => 1, 'id' => 'title', 'text' => 'Title'],
    ['level' => 2, 'id' => 'start', 'text' => 'Getting started'],
], 'headings');
check($result['html'] === oxmark_to_html($markdown), 'same HTML as oxmark_to_html by default');
check(!str_contains($result['html'], 'footnote-ref'), 'footnotes off by default');
echo "PASS defaults\n";

$html = oxmark_render($markdown, ['footnotes' => true])['html'];
check(str_contains($html, '<sup'), 'footnotes on');
$html = oxmark_render("# A\n", ['heading_ids' => false])['html'];
check($html === "<h1>A</h1>\n", "heading ids off: {$html}");
$html = oxmark_render("a <b>x</b>\n", ['preset' => 'commonmark', 'style' => 'commonmark', 'raw_html' => 'allow'])['html'];
check($html === "<p>a <b>x</b></p>\n", "commonmark: {$html}");
$plain = oxmark_render("---\nx: 1\n---\n", ['preset' => 'gfm']);
check($plain['frontmatter'] === null, 'gfm has no frontmatter');
echo "PASS syntax and HTML options\n";

$diagram = "```mermaid\nflowchart LR\n  A --> B\n```\n";
check(str_contains(oxmark_render($diagram)['html'], '<svg '), 'mermaid svg');
check(str_contains(oxmark_render($diagram, ['mermaid' => 'component'])['html'], '<mermaid '), 'mermaid component');
check(str_starts_with(oxmark_render($diagram, ['mermaid' => 'off'])['html'], '<pre'), 'mermaid off');
check(str_contains(oxmark_render($diagram, ['id_prefix' => 'post-7'])['html'], 'id="post-7-0"'), 'id prefix');
echo "PASS mermaid options\n";

expectValueError(static fn () => oxmark_render('x', ['footnote' => true]), 'Unknown option "footnote"');
expectValueError(static fn () => oxmark_render('x', ['footnotes' => 1]), 'must be a bool');
expectValueError(static fn () => oxmark_render('x', ['preset' => 'markdown']), 'Unknown preset');
expectValueError(static fn () => oxmark_render('x', ['id_prefix' => '"><script>']), 'id_prefix');
expectValueError(static fn () => oxmark_render('x', ['load_grammar' => 'not a function']), 'callable');
expectValueError(static fn () => oxmark_render('x', ['auto_detect' => true]), 'Pass both catalog and load_grammar');
echo "PASS option errors\n";

$code = "```rust\nfn main() {}\n```\n\n```php\n<?php echo 1;\n```\n";
$html = oxmark_render($code)['html'];
check(substr_count($html, 'class="shiki') === 2, "embedded grammars highlight: {$html}");
check(str_contains($html, '--shiki-dark'), 'embedded grammars use both themes');
check(!str_contains(oxmark_render($code, ['highlight' => false])['html'], 'shiki'), 'highlight off');
check(!str_contains(oxmark_to_html($code), 'shiki'), 'oxmark_to_html keeps highlighting opt-in');
check(str_contains(oxmark_render("```unknown-lang\nx\n```\n")['html'], '<pre'), 'unknown language');
expectValueError(static fn () => oxmark_render('x', ['highlight' => 'yes']), 'must be a bool');
echo "PASS embedded grammars\n";
