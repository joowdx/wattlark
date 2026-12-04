<?php

declare(strict_types=1);

use Illuminate\Log\Events\MessageLogged;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Tests\Support\Constants;

// T033: port of crates/wattlark-server/tests/us1_secrets_never_leak.rs (SC-005). The second Rust
// test drives the owner screens and waits for the UI. The PHP-only test at the end covers the API
// half: responses, refusals and the database.

test('us1_as5_accounts_never_show_password', function () {
    // Rust captures every tracing line at TRACE; here every message handed to the logger, with
    // its context, whatever the channel's level, plus the log files.
    $logs = '';
    Event::listen(MessageLogged::class, function (MessageLogged $m) use (&$logs): void {
        $logs .= $m->level.' '.$m->message.' '.json_encode($m->context, JSON_PARTIAL_OUTPUT_ON_ERROR)."\n";
    });

    $this->withOwner();
    $responses = [];
    $f = $this->registerPlug();
    $this->settle();
    $this->runSecs(3);

    $r = $this->apiGet("/api/shops/{$f->shop}/accounts");
    expect($r->status())->toBe(200);
    $a = $r->json(0);
    expect($this->keysOf($a))->toBe(['id', 'login', 'password_set_ms', 'shop_id', 'status', 'vendor'])
        ->and($a['login'])->toBe(Constants::TAPO_LOGIN)
        ->and($a['password_set_ms'])->toBeInt();
    $responses[] = $r->getContent();

    // A wrong password makes the plug reject the login: errors get logged.
    $wrong = 'wrong-Secret-11c0de';
    $r = $this->apiPut("/api/accounts/{$f->account}/password", ['password' => $wrong]);
    expect($r->status())->toBe(200, $r->getContent());
    $responses[] = $r->getContent();
    $this->runSecs(15);
    $responses[] = $this->apiPut("/api/accounts/{$f->account}/password", ['password' => Constants::TAPO_PASSWORD])->getContent();
    $this->runSecs(2);
    foreach (["/api/shops/{$f->shop}/accounts", "/api/shops/{$f->shop}/devices", "/api/shops/{$f->shop}/machines", '/api/shops'] as $path) {
        $responses[] = $this->apiGet($path)->getContent();
    }
    $responses[] = $this->scan($f->shop, $f->account)->getContent();
    // A duplicate account is rejected without echoing the body.
    $responses[] = $this->apiPost("/api/shops/{$f->shop}/accounts", [
        'vendor' => 'tplink', 'login' => Constants::TAPO_LOGIN, 'password' => Constants::TAPO_PASSWORD,
    ])->getContent();

    $dump = sqlDump();
    $logs .= collect(glob(storage_path('logs').'/*.log') ?: [])->map(fn ($p) => file_get_contents($p))->implode('');
    expect($logs)->not->toBe('', 'the logger captured nothing');
    foreach ([Constants::TAPO_PASSWORD, $wrong] as $secret) {
        foreach ($responses as $body) {
            expect($body)->not->toContain($secret);
        }
        expect($logs)->not->toContain($secret, 'password in the logs')
            ->and($dump)->not->toContain($secret, 'password in the database');
    }
});

test('ui_forms_never_show_password')->todo('needs the owner screens (Inertia UI, later phase)');

/** Every column of every table, as text (`sql_dump`). */
function sqlDump(): string
{
    $out = '';
    foreach (DB::select("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'") as $t) {
        foreach (DB::select("SELECT name FROM pragma_table_info('{$t->name}')") as $c) {
            foreach (DB::select("SELECT CAST(\"{$c->name}\" AS BLOB) AS v FROM \"{$t->name}\"") as $row) {
                $out .= ($row->v ?? '')."\n";
            }
        }
    }
    expect($out)->toContain(Constants::TAPO_LOGIN);

    return $out;
}

test('api_responses_and_database_never_show_password', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $wrong = 'wrong-Secret-11c0de';
    $responses = [];
    $r = $this->apiGet("/api/shops/{$f->shop}/accounts");
    expect($this->keysOf($r->json(0)))->toBe(['id', 'login', 'password_set_ms', 'shop_id', 'status', 'vendor'])
        ->and($r->json('0.password_set_ms'))->toBeInt();
    $responses[] = $r->getContent();
    $r = $this->apiPut("/api/accounts/{$f->account}/password", ['password' => $wrong]);
    expect($r->status())->toBe(200, $r->getContent());
    $responses[] = $r->getContent();
    // The plugs refuse the wrong password: the 422 does not echo it.
    $r = $this->scan($f->shop, $f->account);
    expect($r->status())->toBe(422, $r->getContent());
    $responses[] = $r->getContent();
    $responses[] = $this->apiPut("/api/accounts/{$f->account}/password", ['password' => Constants::TAPO_PASSWORD])->getContent();
    foreach (["/api/shops/{$f->shop}/accounts", "/api/shops/{$f->shop}/devices", "/api/shops/{$f->shop}/machines", '/api/shops', '/api/audit'] as $path) {
        $responses[] = $this->apiGet($path)->getContent();
    }
    $responses[] = $this->scan($f->shop, $f->account)->getContent();
    // A duplicate account is rejected without echoing the body.
    $responses[] = $this->apiPost("/api/shops/{$f->shop}/accounts", [
        'vendor' => 'tplink', 'login' => Constants::TAPO_LOGIN, 'password' => Constants::TAPO_PASSWORD,
    ])->getContent();
    // So is a malformed one.
    $responses[] = $this->apiPost("/api/shops/{$f->shop}/accounts", ['vendor' => 'nope', 'login' => 'x', 'password' => $wrong])->getContent();

    $dump = sqlDump();
    $log = collect(glob(storage_path('logs').'/*.log') ?: [])->map(fn ($p) => file_get_contents($p))->implode('');
    foreach ([Constants::TAPO_PASSWORD, $wrong, Constants::OWNER_PASSWORD] as $secret) {
        foreach ($responses as $body) {
            expect($body)->not->toContain($secret);
        }
        expect($dump)->not->toContain($secret)
            ->and($log)->not->toContain($secret);
    }
    expect(implode('', $responses))->not->toContain($this->sessionCookie);
});
