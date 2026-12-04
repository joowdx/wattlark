<?php

declare(strict_types=1);

namespace App\Console\Commands\Serve;

/**
 * Starts the web server child of `wattlark:serve`. Production uses {@see FrankenPhpLauncher};
 * development (`php artisan`) uses {@see BuiltinServerLauncher}; tests bind their own.
 */
interface WebLauncher
{
    /**
     * Starts the web server listening on every address (all share one port).
     *
     * @param  non-empty-list<BindAddress>  $listen
     */
    public function start(array $listen): WebChild;
}
