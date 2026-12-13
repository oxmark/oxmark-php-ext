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

$annotated = "```ts\nconst a = 1 // [!code ++]\nconst b = 2 // [!code --]\n// [!code focus]\nlet c // [!code error]\n```\n";
$plain = oxmark_render($annotated)['html'];
check(str_contains($plain, '[!code ++]'), "transformers off by default: {$plain}");
$html = oxmark_render($annotated, ['transformers' => [
    'notation-diff', 'notation-highlight', 'notation-focus', '@shikijs/transformers:notation-error-level',
]])['html'];
check(!str_contains($html, '[!code'), "notations removed: {$html}");
check(str_contains($html, 'class="shiki shiki-themes github-light github-dark has-diff has-focused has-highlighted dark:github-dark"'), "pre classes: {$html}");
check(str_contains($html, '<span class="line diff add">'), "diff add: {$html}");
check(str_contains($html, '<span class="line diff remove">'), "diff remove: {$html}");
check(str_contains($html, '<span class="line focused highlighted error">'), "focus and error: {$html}");
check(substr_count($html, '<span class="line') === 3, "notation-only line dropped: {$html}");
check(oxmark_render($annotated, ['transformers' => []])['html'] === $plain, 'empty transformers');
expectValueError(static fn () => oxmark_render('x', ['transformers' => 'notation-diff']), 'must be a list');
expectValueError(static fn () => oxmark_render('x', ['transformers' => ['a' => 'notation-diff']]), 'must be a list');
expectValueError(static fn () => oxmark_render('x', ['transformers' => [1]]), 'list of strings');
expectValueError(static fn () => oxmark_render('x', ['transformers' => ['notation-diffs']]), 'Unknown transformer "notation-diffs"');
check(oxmark_render($annotated)['css'] === null, 'no css without style-to-class');
$words = "```ts\nconst a = 1 // [!code word:a]\nconst b = 2\n```\n";
$html = oxmark_render($words, ['transformers' => ['notation-highlight-word', 'render-line-number']])['html'];
check(str_contains($html, 'class="highlighted-word">a</span>'), "word highlight: {$html}");
check(str_contains($html, '<span class="line-number">2</span>'), "line numbers: {$html}");
$page = oxmark_render($words, ['transformers' => ['style-to-class']]);
check(!str_contains($page['html'], 'style="'), "style-to-class removes styles: {$page['html']}");
check(preg_match('/<span class="(__shiki_\w+)">const/', $page['html'], $m) === 1, "style-to-class classes: {$page['html']}");
check(str_contains($page['css'], ".{$m[1]}{color:#D73A49;--shiki-dark:#F97583}"), "style-to-class css: {$page['css']}");
check(oxmark_render('x', ['transformers' => ['style-to-class'], 'highlight' => false])['css'] === '', 'css without highlighter');
echo "PASS transformers\n";
