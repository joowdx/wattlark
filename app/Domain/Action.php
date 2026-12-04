<?php

declare(strict_types=1);

namespace App\Domain;

/**
 * What the poller must record (Rust `witness::Action`). Compare with `==`.
 *
 * `atMs` is the variant's one timestamp: `started_ms` (OpenGap, RelayOff), `ended_ms` (CloseGap,
 * RelayOn) or `at_ms` (Restarted). `detail` is CloseGap's `restarted` (null when the gap was not
 * a restart) or Restarted's `detail`; null for every other kind.
 */
final readonly class Action
{
    private function __construct(
        public ActionKind $kind,
        public int $atMs,
        public ?string $detail = null,
    ) {}

    public static function openGap(int $startedMs): self
    {
        return new self(ActionKind::OpenGap, $startedMs);
    }

    public static function closeGap(int $endedMs, ?string $restarted): self
    {
        return new self(ActionKind::CloseGap, $endedMs, $restarted);
    }

    public static function relayOff(int $startedMs): self
    {
        return new self(ActionKind::RelayOff, $startedMs);
    }

    public static function relayOn(int $endedMs): self
    {
        return new self(ActionKind::RelayOn, $endedMs);
    }

    public static function restarted(int $atMs, string $detail): self
    {
        return new self(ActionKind::Restarted, $atMs, $detail);
    }
}
