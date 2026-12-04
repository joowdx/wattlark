<?php

declare(strict_types=1);

namespace App\Recorder\NetDiag;

use App\Domain\GapCause;

/** The result of a diagnosis, with a human-readable detail. */
final readonly class Diagnosis
{
    private function __construct(public GapCause $cause, public string $detail) {}

    /** The server has no route or gateway: its own network is down. */
    public static function serverOffline(string $detail): self
    {
        return new self(GapCause::ServerOffline, $detail);
    }

    public static function routerUnreachable(string $detail): self
    {
        return new self(GapCause::RouterUnreachable, $detail);
    }

    public static function plugUnreachable(string $detail): self
    {
        return new self(GapCause::PlugUnreachable, $detail);
    }

    /** The plug answers on the network, so the failure is in its API (`plug_error`). */
    public static function plugAnswers(string $detail): self
    {
        return new self(GapCause::PlugError, $detail);
    }

    public function cause(): GapCause
    {
        return $this->cause;
    }

    public function detail(): string
    {
        return $this->detail;
    }
}
