<?php

namespace App\Providers;

use Illuminate\Support\ServiceProvider;

class AppServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        // Like the Rust server, the store is created on first open (Laravel refuses a missing file).
        $db = config('database.connections.sqlite.database');
        if ($db !== ':memory:' && ! file_exists($db)) {
            @mkdir(dirname($db), 0700, true);
            touch($db);
            chmod($db, 0600);
        }
    }

    public function boot(): void {}
}
