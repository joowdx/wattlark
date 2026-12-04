<?php

declare(strict_types=1);

namespace App\Domain;

/**
 * Module-level items of crates/wattlark-core/src/witness.rs: witness events and the per-device
 * gap state machine (data-model.md events and State transitions, research.md R2).
 *
 * The types live in their own files for PSR-4: {@see EventKind}, {@see GapCause},
 * {@see Sample}, {@see Action} / {@see ActionKind} and {@see GapTracker}.
 */
final class Witness
{
    /**
     * How far the plug's on-time may lag the time since the last reading before it counts as a
     * restart (request latency and whole-second rounding).
     */
    public const int RESTART_SLACK_MS = 2_000;

    private function __construct() {}
}
