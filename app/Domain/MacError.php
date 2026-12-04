<?php

declare(strict_types=1);

namespace App\Domain;

use InvalidArgumentException;

/** Port of `MacError`: the input was not a MAC address. */
final class MacError extends InvalidArgumentException
{
    public function __construct(public readonly string $input)
    {
        parent::__construct('not a MAC address: '.self::debug($input));
    }

    /** Rust's `{:?}` for a string: quoted, with quotes, backslashes and controls escaped. */
    private static function debug(string $s): string
    {
        $escaped = preg_replace_callback(
            '/[\x00-\x1F\x7F"\\\\]/',
            static fn (array $m): string => match ($m[0]) {
                "\0" => '\0',
                "\t" => '\t',
                "\n" => '\n',
                "\r" => '\r',
                '"' => '\"',
                '\\' => '\\\\',
                default => sprintf('\u{%x}', ord($m[0])),
            },
            $s,
        );

        return '"'.$escaped.'"';
    }
}
