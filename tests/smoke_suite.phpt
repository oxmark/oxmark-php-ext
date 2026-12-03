--TEST--
smoke.php: every check passes
--EXTENSIONS--
oxmark
--FILE--
<?php
require __DIR__ . '/smoke.php';
--EXPECTREGEX--
^(PASS [^\n]+\n)*PASS [^\n]+$
