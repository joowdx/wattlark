<?php

declare(strict_types=1);

namespace App\Recorder\Fake;

use App\Recorder\NetDiag;
use App\Recorder\NetDiag\Diagnosis;

/**
 * Scripted network diagnosis (Rust tests/common `FakeNetDiag`): answers from a queue, then a
 * default; records each call's plug address.
 */
final class FakeNetDiag implements NetDiag
{
    /** @var list<Diagnosis> */
    private array $script = [];

    private ?Diagnosis $default = null;

    /** @var list<?string> */
    private array $calls = [];

    /** The next call answers `$d`. */
    public function push(Diagnosis $d): void
    {
        $this->script[] = $d;
    }

    /** Calls with nothing queued answer `$d` (initially: plug unreachable). */
    public function setDefault(Diagnosis $d): void
    {
        $this->default = $d;
    }

    /** @return list<?string> */
    public function calls(): array
    {
        return $this->calls;
    }

    public function diagnose(?string $plugIp): Diagnosis
    {
        $this->calls[] = $plugIp;
        if ($this->script !== []) {
            return array_shift($this->script);
        }

        return $this->default ?? Diagnosis::plugUnreachable('fake: router answered, plug did not');
    }
}
