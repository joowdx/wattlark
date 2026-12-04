<?php

namespace App\Providers;

use App\Actions\FreeSpace;
use App\Clock\Clock;
use App\Drivers\Registry;
use App\Recorder\LiveSnapshot;
use App\Recorder\NetDiag;
use App\Recorder\NetDiag\OsNetDiag;
use App\Recorder\Recorder;
use App\Secrets\Sealer;
use App\Store\Store;
use Illuminate\Support\ServiceProvider;

/**
 * The recorder's bindings. `wattlark.writer_window_ms` (default 1000) is the writer's batch
 * window; tests set it to 0. Tests swap NetDiag (and the shared Clock, Registry, FreeSpace) with
 * `$this->app->instance(...)` before the Recorder is first resolved.
 */
class RecorderServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->app->singleton(NetDiag::class, fn () => OsNetDiag::system());
        $this->app->singleton(Recorder::class, fn ($app) => new Recorder(
            store: $app->make(Store::class),
            clock: $app->make(Clock::class),
            registry: $app->make(Registry::class),
            sealer: $app->make(Sealer::class),
            netdiag: $app->make(NetDiag::class),
            free: $app->make(FreeSpace::class),
            snapshot: $app->make(LiveSnapshot::class),
            writerWindowMs: (int) config('wattlark.writer_window_ms', 1000),
            version: (string) config('wattlark.version'),
        ));
    }

    public function boot(): void {}
}
