<?php

declare(strict_types=1);

namespace App\Recorder\NetDiag;

/** The operating system, as far as the diagnoser cares. */
enum Os
{
    case MacOs;
    case Linux;

    public static function current(): self
    {
        return PHP_OS_FAMILY === 'Linux' ? self::Linux : self::MacOs;
    }
}
