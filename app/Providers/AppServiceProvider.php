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
        $db = config('database.connections.sqlite.database');
        if ($db !== ':memory:' && ! file_exists($db)) {
            @mkdir(dirname($db), 0700, true);
            touch($db);
            chmod($db, 0600);
        }

        $this->app->singleton(Clock::class, SystemClock::class);
        $this->app->singleton(Registry::class, fn () => Registry::withDefaults());
        $this->app->singleton(Store::class, fn () => Store::open());
        $this->app->singleton(MasterKey::class, fn () => MasterKey::loadOrCreate(config('wattlark.key'))[0]);
        $this->app->singleton(Sealer::class, fn ($app) => new Sealer($app->make(MasterKey::class)));
        $this->app->singleton(LiveSnapshot::class, fn () => new LiveSnapshot);
    }

    public function boot(): void {}
}
