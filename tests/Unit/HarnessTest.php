<?php

it('gives each test its own data directory', function () {
    $db = config('database.connections.sqlite.database');
    expect($db)->toStartWith(sys_get_temp_dir())
        ->and(storage_path())->toBe(dirname($db).'/storage')
        ->and(config('wattlark.version'))->toBe('0.2.0');
    DB::statement('CREATE TABLE t (x)');
    expect(DB::selectOne('PRAGMA journal_mode')->journal_mode)->toBe('wal')
        ->and((int) DB::selectOne('PRAGMA foreign_keys')->foreign_keys)->toBe(1)
        ->and((int) DB::selectOne('PRAGMA busy_timeout')->timeout)->toBe(5000);
});
