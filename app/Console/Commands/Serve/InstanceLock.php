<?php

declare(strict_types=1);

namespace App\Console\Commands\Serve;

/**
 * Exclusive lock on `<data dir>/wattlark.lock`, held for the life of the server (Rust
 * `InstanceLock`, compat.md §6): a non-blocking `flock(LOCK_EX)`, the same lock the Rust server
 * takes, so neither server can start while the other runs. The file is never truncated or deleted.
 */
final class InstanceLock
{
    /** @param resource $handle */
    private function __construct(private mixed $handle, public readonly string $path) {}

    /** @throws StartError */
    public static function acquire(string $dataDir): self
    {
        $path = ($dataDir === '/' ? '' : rtrim($dataDir, '/')).'/wattlark.lock';
        $f = @fopen($path, 'c');
        if ($f === false) {
            throw StartError::lockFile($path, self::lastError('cannot open'));
        }
        if (! flock($f, LOCK_EX | LOCK_NB)) {
            fclose($f);
            throw StartError::locked($dataDir, $path);
        }

        return new self($f, $path);
    }

    public function release(): void
    {
        if (is_resource($this->handle)) {
            flock($this->handle, LOCK_UN);
            fclose($this->handle);
        }
    }

    public function __destruct()
    {
        $this->release();
    }

    private static function lastError(string $fallback): string
    {
        $msg = error_get_last()['message'] ?? $fallback;

        return preg_replace('/^fopen\([^)]*\): (Failed to open stream: )?/', '', $msg) ?? $msg;
    }
}
