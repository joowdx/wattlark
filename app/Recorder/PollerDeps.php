<?php

declare(strict_types=1);

namespace App\Recorder;

use App\Clock\Clock;
use App\Drivers\Registry;
use App\Store\Store;

/** What every poller shares (Rust `poller::Deps`). */
final readonly class PollerDeps
{
    public function __construct(
        public Store $store,
        public Clock $clock,
        public Registry $registry,
        public Writer $writer,
        public LiveState $live,
        public NetDiag $netdiag,
        public Rediscovery $rediscovery,
    ) {}
}
