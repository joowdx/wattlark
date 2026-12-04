<?php

// T096: `wattlark:import` (contracts/cli.md, research.md R9, data-model.md Migration run, 006 US3).
// Every case imports a temp copy of tests/Fixtures/bench.db (a Rust-written database recorded on
// fake plugs, with its throwaway master key bench.key) and checks that the source file's SHA-256
// never changes. The source lives in its own directory, as the Rust server's data dir would.

use App\Console\Commands\Serve\InstanceLock;
use App\Drivers\Fake\PlugState;
use App\Import\Copier;
use App\Import\TableChecksum;
use App\Import\VacuumInto;
use App\Secrets\Sealer;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\DB;
use Pdo\Sqlite;
use Symfony\Component\Console\Output\BufferedOutput;
use Tests\Support\Constants;

const IMP_TABLES = [
    '_sqlx_migrations', 'audit_log', 'devices', 'events', 'machine_devices', 'machines', 'readings',
    'readings_minute', 'server_runs', 'sessions', 'shops', 'users', 'vendor_accounts',
];

/** The test's data directory (dirname of WATTLARK_DB). */
function impDir(): string
{
    return dirname((string) config('wattlark.db'));
}

/** Copies the fixture into `<dataDir>/old/wattlark.db` and the key to WATTLARK_KEY; returns the source path. */
function impSource(object $t): string
{
    $dir = impDir().'/old';
    @mkdir($dir, 0o700, true);
    $src = $dir.'/wattlark.db';
    copy(base_path('tests/Fixtures/bench.db'), $src);
    $key = (string) config('wattlark.key');
    copy(base_path('tests/Fixtures/bench.key'), $key);
    chmod($key, 0o600);

    return $src;
}

/** @return array{0: int, 1: string} exit code and output */
function impRun(string $source, ?string $target = null): array
{
    $out = new BufferedOutput;
    $args = ['source' => $source];
    if ($target !== null) {
        $args['--target'] = $target;
    }
    $code = Artisan::call('wattlark:import', $args, $out);

    return [$code, $out->fetch()];
}

function impRo(string $path): Sqlite
{
    return new Sqlite('sqlite:'.$path, null, null, [
        Sqlite::ATTR_OPEN_FLAGS => Sqlite::OPEN_READONLY,
        PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,
    ]);
}

/** The single report in `$dir`, decoded. */
function impReport(string $dir): stdClass
{
    $files = glob($dir.'/import-*.json');
    expect($files)->toHaveCount(1);

    return json_decode((string) file_get_contents($files[0]), false, 512, JSON_THROW_ON_ERROR);
}

/** Nothing but the given names is left next to the target (no temp copy). */
function impNoTemp(string $dir): void
{
    expect(glob($dir.'/*.import-*'))->toBe([]);
}

/** Asserts a refusal: exit code, message, report result, no target, no temp, source unchanged. */
function impRefused(object $t, string $src, string $before, int $code, string $message, string $result, ?string $target = null): stdClass
{
    $target ??= impDir().'/laravel.db';
    $existed = file_exists($target);
    $targetSha = $existed ? hash_file('sha256', $target) : null;
    [$exit, $out] = impRun($src, $target);
    expect($exit)->toBe($code, $out)
        ->and($out)->toContain($message)
        ->and(hash_file('sha256', $src))->toBe($before)
        ->and(file_exists($target))->toBe($existed);
    if ($existed) {
        expect(hash_file('sha256', $target))->toBe($targetSha);
    }
    impNoTemp(dirname($target));
    $report = impReport(dirname($target));
    expect($report->result)->toBe($result)
        ->and($report->source)->toBe(realpath($src))
        ->and($report->target)->toBe($target);

    return $report;
}

test('f006_us3_as1_every_table_keeps_its_counts_and_checksums_and_the_report_lists_them', function () {
    $src = impSource($this);
    $before = hash_file('sha256', $src);
    $target = impDir().'/laravel.db';

    [$code, $out] = impRun($src, $target);

    expect($code)->toBe(0, $out)
        ->and(hash_file('sha256', $src))->toBe($before)
        ->and(is_file($target))->toBeTrue()
        ->and(fileperms($target) & 0o777)->toBe(0o600);
    impNoTemp(impDir());

    $source = impRo($src);
    $copy = impRo($target);
    $report = impReport(impDir());
    expect($report->result)->toBe('ok')
        ->and($report->source)->toBe(realpath($src))
        ->and($report->target)->toBe($target)
        ->and($report->started_ms)->toBeInt()
        ->and($report->finished_ms)->toBeGreaterThanOrEqual($report->started_ms)
        ->and((array) $report->chain_before)->toBe(['ok' => true, 'length' => 5, 'first_bad_seq' => null])
        ->and((array) $report->chain_after)->toBe(['ok' => true, 'length' => 5, 'first_bad_seq' => null])
        ->and(array_keys((array) $report->tables))->toBe(IMP_TABLES);
    foreach (IMP_TABLES as $table) {
        $n = (int) $source->query("SELECT count(*) FROM \"$table\"")->fetchColumn();
        $row = $report->tables->{$table};
        $sha = TableChecksum::of($source, $table);
        expect($row->rows_source)->toBe($n, $table)
            ->and($row->rows_target)->toBe($n, $table)
            ->and((int) $copy->query("SELECT count(*) FROM \"$table\"")->fetchColumn())->toBe($n, $table)
            ->and($row->sha256_source)->toBe($sha, $table)
            ->and($row->sha256_target)->toBe($sha, $table)
            ->and(TableChecksum::of($copy, $table))->toBe($sha, $table)
            ->and($out)->toMatch("/\\b$table\\b.*\\b$n\\b/");
    }
    // Readings came across row for row, the Rust migration history is kept and Laravel's
    // migrations table holds the baseline, so `migrate` on start runs nothing.
    expect($report->tables->readings->rows_target)->toBe(90)
        ->and($copy->query('SELECT migration, batch FROM migrations')->fetchAll(PDO::FETCH_NUM))
        ->toBe([['0001_01_01_000000_baseline', 1]])
        ->and($out)->toContain('audit chain: 5 entries before, 5 after')
        ->and($out)->toContain(glob(impDir().'/import-*.json')[0]);

    // No secret anywhere in the output or the report.
    $reportText = file_get_contents(glob(impDir().'/import-*.json')[0]);
    $key = file_get_contents(base_path('tests/Fixtures/bench.key'));
    foreach ([$out, $reportText] as $text) {
        expect($text)->not->toContain(Constants::TAPO_PASSWORD)
            ->and($text)->not->toContain(bin2hex($key))
            ->and($text)->not->toContain($key)
            ->and($text)->not->toContain(base64_encode($key));
    }
});

test('f006_us3_as1_without_target_imports_into_wattlark_db', function () {
    $src = impSource($this);
    $before = hash_file('sha256', $src);
    $target = (string) config('wattlark.db');

    [$code, $out] = impRun($src);

    expect($code)->toBe(0, $out)
        ->and(is_file($target))->toBeTrue()
        ->and(impReport(dirname($target))->target)->toBe($target)
        ->and(hash_file('sha256', $src))->toBe($before);
});

test('f006_us3_as2_chain_verifies_and_the_first_new_change_extends_it', function () {
    $src = impSource($this);
    $before = hash_file('sha256', $src);
    [$code, $out] = impRun($src, (string) config('wattlark.db'));
    expect($code)->toBe(0, $out);

    $r = $this->login();
    expect($r->status())->toBe(200, $r->getContent());
    $this->sessionCookie = $r->getCookie('wl_session', false)?->getValue();

    $r = $this->apiGet('/api/audit/verify');
    expect($r->status())->toBe(200)
        ->and($r->json())->toBe(['entries' => 5, 'ok' => true]);
    $lastRust = DB::selectOne('SELECT hash FROM audit_log WHERE seq = 5')->hash;

    $this->createShop('Second');

    $row = DB::selectOne('SELECT seq, entity, action, prev_hash FROM audit_log ORDER BY seq DESC LIMIT 1');
    expect($row->seq)->toBe(6)
        ->and($row->entity)->toBe('shop')
        ->and($row->action)->toBe('create')
        ->and(bin2hex($row->prev_hash))->toBe(bin2hex($lastRust))
        ->and($this->apiGet('/api/audit/verify')->json())->toBe(['entries' => 6, 'ok' => true])
        ->and(hash_file('sha256', $src))->toBe($before);
});

test('f006_us3_as3_the_sealed_password_decrypts_and_the_plug_records', function () {
    $src = impSource($this);
    $before = hash_file('sha256', $src);
    [$code, $out] = impRun($src, (string) config('wattlark.db'));
    expect($code)->toBe(0, $out);

    $acct = DB::selectOne('SELECT id, password_ct, password_nonce FROM vendor_accounts WHERE id = 1');
    expect($this->app->make(Sealer::class)->decrypt(1, $acct->password_ct, $acct->password_nonce)->expose())
        ->toBe(Constants::TAPO_PASSWORD);

    // The plug answers only to the stored login and password.
    $this->lan()->add(Constants::PLUG_IP, new PlugState(Constants::PLUG_MAC, Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD));
    $rustReadings = $this->countRows('readings');
    $this->runSecs(5);

    expect($this->countRows('readings'))->toBeGreaterThan($rustReadings)
        ->and($this->scalar('SELECT count(*) FROM readings WHERE device_id = 1 AND ts_ms > ?', [
            DB::selectOne('SELECT max(heartbeat_ms) AS m FROM server_runs WHERE id = 1')->m,
        ]))->toBeGreaterThan(0)
        ->and($this->scalar("SELECT count(*) FROM events WHERE device_id = 1 AND kind = 'gap' AND ended_ms IS NULL"))->toBe(0)
        ->and($this->scalar("SELECT count(*) FROM vendor_accounts WHERE status = 'ok'"))->toBe(1)
        ->and(hash_file('sha256', $src))->toBe($before);
});

test('f006_us3_as4_the_old_owner_password_signs_in', function () {
    $src = impSource($this);
    $before = hash_file('sha256', $src);
    [$code, $out] = impRun($src, (string) config('wattlark.db'));
    expect($code)->toBe(0, $out);

    $r = $this->login(Constants::OWNER_LOGIN, Constants::OWNER_PASSWORD);
    expect($r->status())->toBe(200, $r->getContent())
        ->and($r->getCookie('wl_session', false))->not->toBeNull()
        ->and($this->login(Constants::OWNER_LOGIN, Constants::OWNER_PASSWORD.'x')->status())->toBe(401)
        ->and(hash_file('sha256', $src))->toBe($before);
});

test('f006_us3_as5_a_tampered_audit_log_exits_3_and_writes_nothing', function () {
    $src = impSource($this);
    $db = new Sqlite('sqlite:'.$src);
    $db->exec('DROP TRIGGER audit_log_no_update');
    $db->exec("UPDATE audit_log SET data = '{\"name\":\"Elsewhere\",\"time_zone\":\"Asia/Manila\"}' WHERE seq = 2");
    $db = null;
    $before = hash_file('sha256', $src);

    $report = impRefused($this, $src, $before, 3, 'audit chain breaks at seq 2', 'refused:chain_broken');

    expect((array) $report->chain_before)->toBe(['ok' => false, 'length' => 5, 'first_bad_seq' => 2])
        ->and($report->chain_after)->toBeNull()
        ->and((array) $report->tables)->toBe([]);
});

test('import_exits_2_while_the_old_server_holds_its_lock', function () {
    $src = impSource($this);
    $before = hash_file('sha256', $src);
    $held = InstanceLock::acquire(dirname($src));
    try {
        impRefused($this, $src, $before, 2, 'stop the old server first', 'refused:lock_held');
    } finally {
        $held->release();
    }
});

test('import_exits_4_when_the_target_exists', function () {
    $src = impSource($this);
    $before = hash_file('sha256', $src);
    $target = impDir().'/laravel.db';
    file_put_contents($target, 'already here');

    impRefused($this, $src, $before, 4, 'target exists; pass --target= or move it', 'refused:target_exists', $target);
});

test('import_exits_5_without_twice_the_source_size_free', function () {
    $src = impSource($this);
    $before = hash_file('sha256', $src);
    $this->fakeFree->bytes = 2 * filesize($src) - 1;

    impRefused($this, $src, $before, 5, 'MB free', 'refused:disk_space');
    [, $out] = impRun($src, impDir().'/laravel2.db');
    expect($out)->toContain('need 1 MB');
});

test('import_exits_6_when_the_master_key_does_not_match', function () {
    $src = impSource($this);
    $before = hash_file('sha256', $src);
    $key = (string) config('wattlark.key');
    file_put_contents($key, random_bytes(32));

    $report = impRefused($this, $src, $before, 6, 'master key does not match', 'refused:key_mismatch');
    expect((array) $report->tables)->toBe([]);
});

test('import_exits_6_when_the_master_key_is_missing', function () {
    $src = impSource($this);
    $before = hash_file('sha256', $src);
    unlink((string) config('wattlark.key'));

    impRefused($this, $src, $before, 6, 'master key', 'refused:key_mismatch');
    expect(file_exists((string) config('wattlark.key')))->toBeFalse();
});

test('import_exits_7_and_removes_the_temp_copy_when_a_table_differs_after_copy', function () {
    $src = impSource($this);
    $before = hash_file('sha256', $src);
    $this->app->instance(Copier::class, new class implements Copier
    {
        public function copy(Sqlite $source, string $to): void
        {
            (new VacuumInto)->copy($source, $to);
            $db = new Sqlite('sqlite:'.$to);
            $db->exec("UPDATE shops SET name = 'Changed' WHERE id = 1");
        }
    });

    $report = impRefused($this, $src, $before, 7, 'shops', 'refused:mismatch');
    expect($report->tables->shops->sha256_source)->not->toBe($report->tables->shops->sha256_target)
        ->and($report->tables->readings->sha256_source)->toBe($report->tables->readings->sha256_target);
});

test('import_exits_7_when_the_chain_breaks_after_copy', function () {
    $src = impSource($this);
    $before = hash_file('sha256', $src);
    $this->app->instance(Copier::class, new class implements Copier
    {
        public function copy(Sqlite $source, string $to): void
        {
            (new VacuumInto)->copy($source, $to);
            $db = new Sqlite('sqlite:'.$to);
            $db->exec('DROP TRIGGER audit_log_no_update');
            $db->exec('UPDATE audit_log SET ts_ms = ts_ms + 1 WHERE seq = 4');
        }
    });

    $report = impRefused($this, $src, $before, 7, 'audit chain breaks at seq 4', 'refused:mismatch');
    expect((array) $report->chain_after)->toBe(['ok' => false, 'length' => 5, 'first_bad_seq' => 4]);
});

// 006 SC-002: the same number of records in every table, zero differing values, and the change
// history verifies.
test('f006_sc002_every_table_same_count_no_differing_value_and_chain_verifies', function () {
    $src = impSource($this);
    $target = impDir().'/laravel.db';
    [$code, $out] = impRun($src, $target);
    expect($code)->toBe(0, $out);

    $source = impRo($src);
    $copy = impRo($target);
    foreach (IMP_TABLES as $table) {
        // Every value, blobs as hex, rows sorted (some tables have no rowid).
        $rows = function (Sqlite $db) use ($table): array {
            $all = array_map(
                fn ($r) => json_encode(array_map(fn ($v) => is_string($v) ? bin2hex($v) : $v, $r)),
                $db->query("SELECT * FROM \"$table\"")->fetchAll(PDO::FETCH_ASSOC),
            );
            sort($all);

            return $all;
        };
        expect($rows($copy))->toBe($rows($source), $table);
    }
    expect((array) impReport(impDir())->chain_after)->toBe(['ok' => true, 'length' => 5, 'first_bad_seq' => null]);
});
