<?php

declare(strict_types=1);

function expectContains(string $html, string $expected): void
{
    if (!str_contains($html, $expected)) {
        throw new RuntimeException("Expected HTML to contain {$expected}\nActual HTML:\n{$html}");
    }
}

$comark = oxmark_to_html(<<<'MARKDOWN'
::alert{type="info"}
Be **careful**.
::
MARKDOWN);
expectContains($comark, '<alert type="info">Be <strong>careful</strong>.</alert>');
echo "PASS Comark\n";

$shiki = oxmark_to_html(<<<'MARKDOWN'
```ts
const user: string = "Ada";
```
MARKDOWN);
expectContains($shiki, 'class="shiki shiki-themes github-light github-dark');
expectContains($shiki, '<span style="color:#D73A49;--shiki-dark:#F97583">const</span>');
echo "PASS Shiki\n";

$mermaid = oxmark_to_html(<<<'MARKDOWN'
```mermaid
flowchart LR
  A[Start] --> B{Done?}
```
MARKDOWN);
expectContains($mermaid, '<div class="mermaid"');
expectContains($mermaid, '<svg ');
expectContains($mermaid, '>Start<');
expectContains($mermaid, '>Done?<');
expectContains($mermaid, '</svg></div>');
echo "PASS Mermaid\n";

try {
    oxmark_to_html("\xFF");
    throw new RuntimeException('Expected invalid UTF-8 to throw ValueError');
} catch (ValueError) {
    echo "PASS invalid UTF-8\n";
}
