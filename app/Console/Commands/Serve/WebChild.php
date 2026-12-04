<?php

declare(strict_types=1);

namespace App\Console\Commands\Serve;

/** A running web server child (one or more processes). Every method returns at once. */
interface WebChild
{
    /** Every process of the child is still running. */
    public function running(): bool;

    /** No process of the child is running any more. */
    public function stopped(): bool;

    /** Exit code of the first process that ended, once one has. */
    public function exitCode(): ?int;

    /** Whether a client can connect to `$address` now. */
    public function listening(BindAddress $address): bool;

    /** Asks every process to stop (SIGTERM). */
    public function terminate(): void;

    /** Stops every process now (SIGKILL). */
    public function kill(): void;

    /** For the log: pids or a name. */
    public function describe(): string;
}
