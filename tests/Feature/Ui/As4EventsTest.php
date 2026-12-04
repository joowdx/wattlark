<?php

declare(strict_types=1);

// T087: crates/wattlark-server/tests/ui_us4_events.rs on the Inertia screen. The Rust tests read
// the rendered table; here the same facts come from the `Events` props, which the page renders in
// the shop's zone (resources/js/lib/time.ts). The "Older" link is built on the page from
// `filters` and `older_before_id`.

use App\Store\Events;
use App\Store\NewEvent;
use App\Store\Store;
use App\Support\ShopTime;
use Illuminate\Database\ConnectionInterface;

const EVENTS_ZONE = 'Asia/Manila';

function addEvent(int $shop, ?int $machine, ?int $device, string $kind, ?string $cause, int $started, ?int $ended): int
{
    return app(Store::class)->transaction(fn (ConnectionInterface $db): int => Events::insert(
        $db,
        new NewEvent($shop, $device, $machine, $kind, $cause, $started, $ended, "test {$kind}"),
    ));
}

/** The ids of the listed events, top to bottom. */
function listedEvents(array $page): array
{
    return array_column($page['props']['events'], 'id');
}

function eventRow(array $page, int $id): array
{
    foreach ($page['props']['events'] as $e) {
        if ($e['id'] === $id) {
            return $e;
        }
    }
    throw new RuntimeException("event {$id} not listed");
}

/** The shop-local date of an instant, `YYYY-MM-DD`. */
function localDay(int $ms, int $plusDays = 0): string
{
    return (new DateTimeImmutable('@'.intdiv($ms, 1000)))
        ->setTimezone(new DateTimeZone(EVENTS_ZONE))
        ->modify("{$plusDays} days")
        ->format('Y-m-d');
}

test('as4_1_newest_first_with_duration_in_shop_zone', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $now = $this->now();
    $closed = addEvent($f->shop, $f->machine, $f->device, 'gap', 'plug_unreachable', $now - 600_000, $now - 480_000);
    $open = addEvent($f->shop, $f->machine, $f->device, 'relay_off', null, $now - 60_000, null);

    $page = $this->open("/shops/{$f->shop}/events");
    expect($page['component'])->toBe('Events')
        ->and($page['props']['time_zone'])->toBe(EVENTS_ZONE);
    $ids = listedEvents($page);
    expect(array_search($open, $ids, true))->toBeLessThan(array_search($closed, $ids, true));

    expect(eventRow($page, $closed))->toMatchArray([
        'kind' => 'gap', 'cause' => 'plug_unreachable', 'place' => 'Washer 1',
        'started_ms' => $now - 600_000, 'ended_ms' => $now - 480_000,
    ]);
    // The page says "Not recording", "Plug not answering on the network" and "2 min 0 s".
    expect($page['props']['labels']['kinds']['gap'])->toBe('Not recording')
        ->and($page['props']['labels']['causes']['plug_unreachable'])->toBe('Plug not answering on the network');

    // An ongoing event has no end; its duration runs to the server's now ("1 min 0 s").
    $o = eventRow($page, $open);
    expect($o['ended_ms'])->toBeNull()
        ->and($page['props']['labels']['kinds']['relay_off'])->toBe('Relay switched off')
        ->and($page['props']['server_now_ms'] - $o['started_ms'])->toBe(60_000);
});

test('as4_2_filters_round_trip_in_url', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $dryer = $this->createMachine($f->shop, 'Dryer 1');
    $day = localDay($this->now());
    $at = ShopTime::localMidnightMs($day, EVENTS_ZONE) + 3_600_000;
    $earlier = ShopTime::localMidnightMs(localDay($this->now(), -3), EVENTS_ZONE) + 3_600_000;

    $want = addEvent($f->shop, $f->machine, $f->device, 'gap', 'plug_unreachable', $at, $at + 30_000);
    $otherCause = addEvent($f->shop, $f->machine, $f->device, 'gap', 'auth_failed', $at + 60_000, $at + 90_000);
    $otherMachine = addEvent($f->shop, $dryer, $f->device, 'gap', 'plug_unreachable', $at, $at + 30_000);
    $otherDay = addEvent($f->shop, $f->machine, $f->device, 'gap', 'plug_unreachable', $earlier, $earlier + 30_000);

    $all = listedEvents($this->open("/shops/{$f->shop}/events"));
    expect($all)->toContain($want, $otherCause, $otherMachine, $otherDay);

    $page = $this->open("/shops/{$f->shop}/events?machine_id={$f->machine}&kind=gap&cause=plug_unreachable&from={$day}&to={$day}");
    expect(listedEvents($page))->toBe([$want]);

    // The filter form shows what the address says, so a reload or bookmark keeps the view.
    expect($page['props']['filters'])->toBe([
        'machine_id' => (string) $f->machine, 'kind' => 'gap', 'cause' => 'plug_unreachable',
        'from' => $day, 'to' => $day,
    ])->and(array_column($page['props']['machines'], 'name'))->toBe(['Washer 1', 'Dryer 1']);

    // Nothing matches: the page says so.
    $page = $this->open("/shops/{$f->shop}/events?machine_id={$dryer}&cause=auth_failed");
    expect(listedEvents($page))->toBe([])
        ->and($page['props']['fields'])->toBe([]);
});

test('as4_3_older_page_no_duplicates_or_skips', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $base = $this->now() - 10_000_000;
    $made = [];
    for ($i = 0; $i < 150; $i++) {
        // Pairs share a start time, so paging must break ties by id.
        $t = $base + intdiv($i, 2) * 1000;
        $made[] = addEvent($f->shop, $f->machine, $f->device, 'relay_off', null, $t, $t + 500);
    }

    $path = "/shops/{$f->shop}/events?kind=relay_off";
    $seen = [];
    $pages = 0;
    while (true) {
        $page = $this->open($path);
        $ids = listedEvents($page);
        $seen = [...$seen, ...$ids];
        $pages++;
        $older = $page['props']['older_before_id'];
        if ($older === null) {
            break;
        }
        expect($ids)->toHaveCount(100)
            ->and($older)->toBe(end($ids))
            ->and($page['props']['filters']['kind'])->toBe('relay_off');
        // The page's "Older" link keeps the filters and adds `before_id`.
        $path = "/shops/{$f->shop}/events?".http_build_query(array_filter($page['props']['filters']) + ['before_id' => $older]);
        expect($pages)->toBeLessThan(5, 'paging does not end');
    }
    expect($pages)->toBe(2)
        ->and($page['props']['newest'])->toBeTrue()
        ->and($seen)->toHaveCount(150);
    sort($seen);
    sort($made);
    expect($seen)->toBe($made);
});

test('from_after_to_refused', function () {
    $this->withOwner();
    $shop = $this->createShop('Main');

    $r = $this->web('GET', "/shops/{$shop}/events?from=2026-11-20&to=2026-11-10", inertia: true);
    expect($r->status())->toBe(400, $r->getContent());
    $page = $this->pageOf($r);
    expect($page['component'])->toBe('Events')
        ->and($page['props']['fields']['to'])->toContain('on or after')
        // The refused values stay in the form.
        ->and($page['props']['filters']['from'])->toBe('2026-11-20')
        ->and($page['props']['events'])->toBe([]);

    $r = $this->web('GET', "/shops/{$shop}/events?from=2026-13-01", inertia: true);
    expect($r->status())->toBe(400)
        ->and($this->pageOf($r)['props']['fields'])->toHaveKey('from');
});

test('events_of_an_unknown_shop_are_not_found', function () {
    $this->withOwner();
    expect($this->web('GET', '/shops/999/events', inertia: true)->status())->toBe(404);
});

test('local_midnight_is_the_first_instant_of_the_day_in_the_zone', function () {
    expect(ShopTime::localMidnightMs('2026-12-04', 'Asia/Manila'))->toBe(gmmktime(16, 0, 0, 12, 3, 2026) * 1000)
        // Chile skips 00:00 to 01:00 on 6 September 2026: the day starts at 01:00 -03.
        ->and(ShopTime::localMidnightMs('2026-09-06', 'America/Santiago'))->toBe(gmmktime(4, 0, 0, 9, 6, 2026) * 1000)
        ->and(ShopTime::localDateRangeMs('2026-12-04', '2026-12-04', 'UTC'))
        ->toBe([gmmktime(0, 0, 0, 12, 4, 2026) * 1000, gmmktime(0, 0, 0, 12, 5, 2026) * 1000]);
});
