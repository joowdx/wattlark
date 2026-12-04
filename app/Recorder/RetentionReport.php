<?php

declare(strict_types=1);

namespace App\Recorder;

/** What one retention run did (Rust `retention::Report`). */
final readonly class RetentionReport
{
    public function __construct(public int $minutes = 0, public int $deleted = 0) {}
}
