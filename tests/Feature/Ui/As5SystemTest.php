<?php

declare(strict_types=1);

// T089: crates/wattlark-server/tests/ui_us5_system.rs on the Inertia screen. The Rust tests read
// the rendered banners, storage and history table; here the same facts come from the shared
// `banners` prop and the `System` props. `POST /system/verify` answers 303 to `/system`, which
// then carries the result once.

use App\Actions\StorageEstimate;
use App\Store\Store;
use Tests\Support\Constants;

/** Runs `$sql` with the audit triggers dropped, as someone with raw file access could. */
function tamperHistory(string $sql): void
{
    $w = app(Store::class)->writer();
    foreach (['audit_log_no_update', 'audit_log_no_delete', 'audit_log_chain'] as $trigger) {
        $w->statement("DROP TRIGGER IF EXISTS {$trigger}");
    }
    $w->statement($sql);
}

/** @return list<string> */
function systemShopPages(int $shop): array
{
    $pages = array_map(fn (string $s): string => "/shops/{$shop}/{$s}", ['status', 'machines', 'plugs', 'accounts', 'events', 'settings']);

    return [...$pages, '/system', '/shops/new'];
}

function bannerOf(array $page, string $kind): ?array
{
    foreach ($page['props']['banners'] as $b) {
        if ($b['kind'] === $kind) {
            return $b;
        }
    }

    return null;
}

test('as5_1_low_storage_banner_on_every_page', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $this->runSecs(60);
    $perDay = StorageEstimate::estimate(app(Store::class)->reader(), $this->fakeFree, $this->now())['bytes_per_day'];
    expect($perDay)->toBeGreaterThan(0);

    // Plenty of room: no banner, and the system page shows the estimate.
    $page = $this->open('/system');
    expect($page['component'])->toBe('System')
        ->and(bannerOf($page, 'storage_low'))->toBeNull()
        ->and($page['props']['storage']['days_left'])->toStartWith('About ');

    // Three and a half days' worth left.
    $this->fakeFree->bytes = intdiv($perDay * 7, 2);
    $page = $this->open('/system');
    expect($page['props']['storage']['days_left'])->toContain('3')
        ->and($page['props']['storage']['low'])->toBeTrue();

    foreach (systemShopPages($f->shop) as $path) {
        $page = $this->open($path);
        $b = bannerOf($page, 'storage_low');
        expect($b)->not->toBeNull("{$path}: no storage banner")
            ->and($b['text'])->toContain('about 3 days')
            ->and($b['href'])->toBe('/system');
    }
});

test('as5_2_verify_intact_and_broken', function () {
    $this->withOwner();
    $shop = $this->createShop('Main St');
    $this->createMachine($shop, 'Washer 1');
    $this->createMachine($shop, 'Washer 2');
    $entries = $this->countRows('audit_log');

    // The form posts to /system/verify.
    expect($this->open('/system')['props']['audit_ok'])->toBeTrue();
    $r = $this->web('POST', '/system/verify');
    $r->assertRedirect('/system');
    $page = $this->follow($r);
    expect($page['component'])->toBe('System')
        ->and($page['props']['verify'])->toBe(['ok' => true, 'entries' => $entries, 'first_bad_seq' => null])
        ->and(bannerOf($page, 'audit_broken'))->toBeNull();
    // The result is shown once.
    expect($this->open('/system')['props']['verify'])->toBeNull();

    tamperHistory('UPDATE audit_log SET entity_id = 999 WHERE seq = 2');
    $page = $this->follow($this->web('POST', '/system/verify'));
    expect($page['props']['verify'])->toMatchArray(['ok' => false, 'first_bad_seq' => 2])
        ->and($page['props']['audit_ok'])->toBeFalse();

    foreach (systemShopPages($shop) as $path) {
        $b = bannerOf($this->open($path), 'audit_broken');
        expect($b)->not->toBeNull("{$path}: no broken-history banner")
            ->and($b['text'])->toContain('failed verification');
    }
});

test('as5_3_history_newest_first_paged_no_passwords', function () {
    $this->withOwner();
    $shop = $this->createShop('Main St');
    $this->createAccount($shop, Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD);
    for ($i = 1; $i <= 60; $i++) {
        $this->createMachine($shop, "Washer {$i}");
    }
    $total = (int) app(Store::class)->reader()->scalar('SELECT max(seq) FROM audit_log');

    $path = '/system';
    $seen = [];
    $pages = 0;
    while (true) {
        $r = $this->web('GET', $path, inertia: true);
        $r->assertOk();
        $body = $r->getContent();
        expect($body)->not->toContain(Constants::TAPO_PASSWORD)
            ->and($body)->not->toContain(Constants::OWNER_PASSWORD);
        $page = $this->pageOf($r);
        $pages++;
        $rows = $page['props']['history'];
        $seqs = array_column($rows, 'seq');
        $sorted = $seqs;
        rsort($sorted);
        expect($seqs)->toBe($sorted);
        if ($pages === 1) {
            expect($seqs[0])->toBe($total)
                ->and($page['props']['newest'])->toBeFalse();
            $first = $rows[0];
            expect($first['who'])->toBe(Constants::OWNER_LOGIN)
                ->and($first['what'])->toContain('Machine')
                ->and($first['what'])->toContain('added')
                ->and($first['what'])->toContain('Washer 60')
                ->and($first['ts_ms'])->toBeInt()
                ->and($first['time_zone'])->toBeString();
        } else {
            expect($page['props']['newest'])->toBeTrue();
        }
        $seen = [...$seen, ...$seqs];
        $older = $page['props']['older_before_seq'];
        if ($older === null) {
            break;
        }
        expect($seqs)->toHaveCount(50)
            ->and($older)->toBe(end($seqs));
        $path = "/system?before_seq={$older}";
    }

    expect($pages)->toBe(2)
        ->and(count(array_unique($seen)))->toBe(count($seen))
        ->and(count($seen))->toBe($total);
});

test('a_secret_field_is_never_shown', function () {
    $this->withOwner();
    $shop = $this->createShop('Main St');
    $account = $this->createAccount($shop, Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD);
    $this->apiPut("/api/accounts/{$account}/password", ['password' => 'another-secret-9'])->assertSuccessful();

    $page = $this->open('/system');
    foreach ($page['props']['history'] as $row) {
        expect(strtolower($row['what']))->not->toContain('password_hash')
            ->and($row['what'])->not->toContain('ciphertext')
            ->and($row['what'])->not->toContain('nonce');
    }
    expect(json_encode($page))->not->toContain('another-secret-9');
});

test('a_bad_before_seq_is_the_newest_page', function () {
    $this->withOwner();
    $this->createShop('Main St');
    foreach (['abc', '0', '-3'] as $bad) {
        $page = $this->open("/system?before_seq={$bad}");
        expect($page['component'])->toBe('System')
            ->and($page['props']['newest'])->toBeFalse()
            ->and($page['props']['history'])->not->toBeEmpty();
    }
});
