<?php

declare(strict_types=1);

namespace App\Drivers\Fake;

/** Handle to one fake plug; every holder of the handle shares its state. */
final class FakePlug
{
    public function __construct(private readonly PlugState $state) {}

    /** The live state (Rust returns a lock guard; here the shared object itself). */
    public function state(): PlugState
    {
        return $this->state;
    }

    /** @param callable(PlugState): void $f */
    public function set(callable $f): void
    {
        $f($this->state);
    }

    public function calls(): int
    {
        return $this->state->calls;
    }
}
