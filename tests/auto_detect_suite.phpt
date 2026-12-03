--TEST--
auto_detect.php: every check passes
--EXTENSIONS--
oxmark
--FILE--
<?php
require __DIR__ . '/auto_detect.php';
--EXPECTREGEX--
^(PASS [^\n]+\n)*PASS [^\n]+$
