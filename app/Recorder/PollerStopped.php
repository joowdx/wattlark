<?php

declare(strict_types=1);

namespace App\Recorder;

use RuntimeException;

/** Thrown inside a tick once its poller was stopped (Rust aborts the task at its next await). */
final class PollerStopped extends RuntimeException {}
