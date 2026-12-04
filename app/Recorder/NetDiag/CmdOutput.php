<?php

declare(strict_types=1);

namespace App\Recorder\NetDiag;

final readonly class CmdOutput
{
    public function __construct(public bool $success, public string $stdout) {}
}
