--TEST--
options.php: every check passes
--EXTENSIONS--
oxmark
--FILE--
<?php
require __DIR__ . '/options.php';
--EXPECTREGEX--
^(PASS [^\n]+\n)*PASS [^\n]+$
