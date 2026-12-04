<?php

declare(strict_types=1);

namespace App\Clock;

/**
 * The default Clock::sleep(): sleep until mono has moved by $ms.
 *
 * @phpstan-require-implements Clock
 */
trait SleepsOnMono
{
    public function sleep(int $ms): void
    {
        $this->sleepUntil($this->monoMs() + $ms);
    }
}
