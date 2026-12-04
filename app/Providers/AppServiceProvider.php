<?php

namespace App\Providers;

use App\Clock\Clock;
use App\Clock\SystemClock;
use App\Drivers\Registry;
use App\Recorder\LiveSnapshot;
use App\Secrets\MasterKey;
use App\Secrets\Sealer;
use App\Store\Store;
use Illuminate\Support\ServiceProvider;

/**
 * Shared bindings for the web process and the recorder. Tests swap any of them with
 * `$this->app->instance(...)` (FakeClock, a Registry over FakeLan).
 */
class AppServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        // Like the Rust server, the store is created on first open (Laravel refuses a missing file).
        // Done when the first sqlite connection is made, not at boot, so `wattlark:serve` takes
        // the instance lock before the file exists (compat.md §6).
        $this->app->afterResolving('db', function ($db, $app): void {
            $db->extend('sqlite', function (array $config, string $name) use ($app) {
                $path = $config['database'] ?? '';
                if ($path !== '' && $path !== ':memory:' && ! str_contains($path, 'mode=memory') && ! file_exists($path)) {
                    @mkdir(dirname($path), 0700, true);
                    touch($path);
                    chmod($path, 0600);
                }

                return $app['db.factory']->make($config, $name);
            });
        });

        $this->app->singleton(Clock::class, SystemClock::class);
        $this->app->singleton(Registry::class, fn () => Registry::withDefaults());
        $this->app->singleton(Store::class, fn () => Store::open());
        $this->app->singleton(MasterKey::class, fn () => MasterKey::loadOrCreate(config('wattlark.key'))[0]);
        $this->app->singleton(Sealer::class, fn ($app) => new Sealer($app->make(MasterKey::class)));
        $this->app->singleton(LiveSnapshot::class, fn () => new LiveSnapshot);
    }

    public function boot(): void {}
}
