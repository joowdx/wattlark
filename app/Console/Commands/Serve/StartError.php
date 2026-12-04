<?php

declare(strict_types=1);

namespace App\Console\Commands\Serve;

use RuntimeException;
use Throwable;

/**
 * Why `wattlark:serve` refuses to start (Rust `StartError` and `ConfigError`); the message is
 * printed after `wattlark-server: ` and the command exits 1.
 */
final class StartError extends RuntimeException
{
    public const string BIND = 'bind';

    public const string LOCKED = 'locked';

    public const string LOCK_FILE = 'lock_file';

    public const string DATA_DIR = 'data_dir';

    public const string STORE = 'store';

    private function __construct(public readonly string $kind, string $message, ?Throwable $previous = null)
    {
        parent::__construct($message, 0, $previous);
    }

    public static function bind(string $value): self
    {
        return new self(self::BIND, 'WATTLARK_BIND is not a socket address: '.json_encode($value, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE));
    }

    public static function locked(string $dataDir, string $lockPath): self
    {
        return new self(self::LOCKED, "another wattlark server is using {$dataDir} (lock {$lockPath} is held); only one server may poll the plugs");
    }

    public static function lockFile(string $lockPath, string $reason): self
    {
        return new self(self::LOCK_FILE, "cannot open lock file {$lockPath}: {$reason}");
    }

    public static function dataDir(string $dir, string $reason): self
    {
        return new self(self::DATA_DIR, "cannot create data directory {$dir}: {$reason}");
    }

    public static function store(string $reason, ?Throwable $previous = null): self
    {
        return new self(self::STORE, "database: {$reason}", $previous);
    }
}
