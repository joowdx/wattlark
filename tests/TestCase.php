<?php

namespace Tests;

use Illuminate\Contracts\Console\Kernel;
use Illuminate\Filesystem\Filesystem;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Testing\TestCase as BaseTestCase;

/**
 * Every test gets its own data directory: database, master key, lock and storage
 * (port of crates/wattlark-server/tests/common `config_for`).
 */
abstract class TestCase extends BaseTestCase
{
    protected string $dataDir;

    public function createApplication(): Application
    {
        $this->dataDir ??= sys_get_temp_dir().'/wattlark-test-'.bin2hex(random_bytes(6));
        @mkdir($this->dataDir, 0700, true);

        $env = [
            'WATTLARK_DB' => $this->dataDir.'/wattlark.db',
            'WATTLARK_KEY' => $this->dataDir.'/master.key',
            'WATTLARK_BIND' => '127.0.0.1:0',
            'LARAVEL_STORAGE_PATH' => $this->dataDir.'/storage',
            'DB_DATABASE' => $this->dataDir.'/wattlark.db',
        ];
        foreach ($env as $k => $v) {
            putenv("$k=$v");
            $_ENV[$k] = $v;
            $_SERVER[$k] = $v;
        }

        $app = require __DIR__.'/../bootstrap/app.php';
        // No .env is read: the server takes only WATTLARK_* from the environment.
        touch($this->dataDir.'/.env');
        $app->useEnvironmentPath($this->dataDir);
        $app->make(Kernel::class)->bootstrap();

        return $app;
    }

    /** Stops the app and boots a new one on the same data directory. */
    protected function restartApp(): void
    {
        $this->app->flush();
        $this->refreshApplication();
    }

    protected function tearDown(): void
    {
        parent::tearDown();
        // The facade root is gone once the app is flushed (browser tests flush it first).
        if (isset($this->dataDir) && is_dir($this->dataDir)) {
            (new Filesystem)->deleteDirectory($this->dataDir);
        }
    }
}
