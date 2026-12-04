<?php

namespace App\Providers;

use App\Actions\DiskFreeSpace;
use App\Actions\FreeSpace;
use Illuminate\Support\ServiceProvider;

/** The JSON API's services: free space of the data directory for `/api/health`. */
class ApiServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->app->singleton(FreeSpace::class, function (): FreeSpace {
            $db = (string) config('database.connections.'.config('database.default').'.database');

            return new DiskFreeSpace($db === '' || $db === ':memory:' ? storage_path() : dirname($db));
        });
    }

    public function boot(): void {}
}
