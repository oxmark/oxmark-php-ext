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
