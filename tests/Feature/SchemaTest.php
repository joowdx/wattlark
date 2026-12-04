<?php

use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\DB;

// Checkpoint for Phase 2: `php artisan migrate` builds the Rust schema (research R9).
it('builds the same schema as the Rust server', function () {
    Artisan::call('migrate', ['--force' => true]);

    $ours = DB::select("SELECT type, name, sql FROM sqlite_master WHERE name NOT IN ('migrations', 'sqlite_sequence') AND name NOT LIKE 'migrations_%' AND name NOT LIKE 'sqlite_autoindex_%' ORDER BY type, name");
    $bench = new PDO('sqlite:'.base_path('tests/Fixtures/bench.db'), null, null, [PDO::SQLITE_ATTR_OPEN_FLAGS => PDO::SQLITE_OPEN_READONLY]);
    $rust = $bench->query("SELECT type, name, sql FROM sqlite_master WHERE name NOT IN ('_sqlx_migrations', 'sqlite_sequence') AND name NOT LIKE 'sqlite_autoindex_%' ORDER BY type, name")->fetchAll(PDO::FETCH_ASSOC);

    expect(array_map(fn ($r) => (array) $r, $ours))->toBe($rust)
        ->and(DB::table('migrations')->pluck('migration', 'batch')->all())->toBe([1 => '0001_01_01_000000_baseline']);
});
