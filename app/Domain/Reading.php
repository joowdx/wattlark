<?php

declare(strict_types=1);

namespace App\Domain;

/** One sample from a metering device (data-model.md readings). */
final readonly class Reading
{
    /**
     * @param  int|null  $onTimeS  seconds the relay has been on, as reported by the plug
     *                             (research.md R2). Not stored.
     *
     * @throws ReadingError when power, voltage or current is negative or not finite
     */
    public function __construct(
        public int $tsMs,
        public float $powerW,
        public ?float $voltageV,
        public ?float $currentA,
        public bool $relayOn,
        public ?int $onTimeS,
    ) {
        if (! is_finite($powerW) || $powerW < 0.0) {
            throw ReadingError::power($powerW);
        }
        foreach (['voltage' => $voltageV, 'current' => $currentA] as $name => $v) {
            if ($v !== null && (! is_finite($v) || $v < 0.0)) {
                throw ReadingError::field($name);
            }
        }
    }
}
