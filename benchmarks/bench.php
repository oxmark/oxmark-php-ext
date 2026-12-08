<?php
// Times one Markdown to HTML engine on one file and prints `median-ms md5-prefix`.
// usage: php [-d extension=...] bench.php <engine> <file> <runs>
// engines: ext-comark, ext-gfm and ext-hl (this extension: Comark defaults, the GFM preset,
// and Comark defaults with the embedded grammars), league-gfm and league-cm
// (league/commonmark), parsedown. Files under 1 KB are rendered 1,000 times per run;
// each run follows 3 warm-up renders.
[$_, $engine, $file, $n] = $argv;
$md = file_get_contents($file);
$reps = strlen($md) < 1024 ? 1000 : 1;
if (str_starts_with($engine, 'league') || $engine === 'parsedown') require __DIR__.'/vendor/autoload.php';
$f = match ($engine) {
    'ext-comark' => fn($s) => oxmark_render($s, ['highlight' => false])['html'],
    'ext-gfm' => fn($s) => oxmark_render($s, ['preset' => 'gfm', 'highlight' => false])['html'],
    'ext-hl' => fn($s) => oxmark_render($s)['html'],
    'league-gfm' => (function () { $c = new League\CommonMark\GithubFlavoredMarkdownConverter(); return fn($s) => $c->convert($s)->getContent(); })(),
    'league-cm' => (function () { $c = new League\CommonMark\CommonMarkConverter(); return fn($s) => $c->convert($s)->getContent(); })(),
    'parsedown' => (function () { $p = new Parsedown(); return fn($s) => $p->text($s); })(),
};
$out = $f($md);
for ($i = 0; $i < 2; $i++) $f($md);
$t = [];
for ($i = 0; $i < $n; $i++) { $s = hrtime(true); for ($r = 0; $r < $reps; $r++) $f($md); $t[] = (hrtime(true) - $s) / 1e6; }
sort($t);
printf("%.4f %s\n", $t[intdiv($n, 2)], substr(md5($out), 0, 16));
