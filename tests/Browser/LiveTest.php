<?php

declare(strict_types=1);

// T083 (browser half): crates/wattlark-browser-tests/tests/live.rs, 005 US2 in a real browser:
// live values, gaps, a cut connection and old values. The live feed is the short one of
// BrowserHelpers; the recorder runs in the test, one fake second per real second waited.

use App\Drivers\DriverError;

const LIVE_THRESHOLD_S = 5;

/** The status card of the seeded plug, as a JS expression. */
function card(object $s): string
{
    return "document.getElementById('device-{$s->device}')";
}

/** Opens the status page signed in, and waits for the plug's first reading on it. */
function openStatus(object $t, object $s)
{
    $t->runSecs(2);
    $page = $t->signIn("/shops/{$s->shop}/status", live: true);
    expect($t->pump($page, card($s).'?.dataset.state === \'recording\' && /\d W/.test('.card($s).'.textContent)', 5))
        ->not->toBeNull('no reading on the status page');
    $page->script('window.__same_page = 1');

    return $page;
}

test('as2_1_values_update_within_2s_without_reload', function () {
    $s = $this->seedBrowser(LIVE_THRESHOLD_S);
    $page = openStatus($this, $s);
    expect($page->script(card($s).'.textContent'))->toContain('2 W');

    $s->plug->set(function ($p) {
        $p->powerW = 1234.5;
        $p->voltageV = 229.4;
        $p->currentA = 5.38;
    });
    $took = $this->pump($page, card($s).".textContent.includes('1,235')", 2.5);
    expect($took)->not->toBeNull('power did not update within 2 s: '.$page->script(card($s).'.textContent'));
    $text = $page->script(card($s).'.textContent');
    expect($text)->toContain('229.4 V')
        ->and($text)->toContain('5.38 A')
        ->and($text)->toMatch('/\d+\.\d s ago/')
        ->and($page->script('window.__same_page'))->toBe(1);
});

test('as2_2_gap_appears_within_threshold_plus_3s', function () {
    $s = $this->seedBrowser(LIVE_THRESHOLD_S);
    $page = openStatus($this, $s);

    $s->plug->set(fn ($p) => $p->failure = DriverError::unreachable('gone'));
    $took = $this->pump($page, card($s).".dataset.state === 'gap'", LIVE_THRESHOLD_S + 3);
    expect($took)->not->toBeNull('no gap on screen within threshold + 3 s: '.$page->script(card($s).'.outerHTML'));

    $text = $page->script(card($s).'.textContent');
    expect($text)->toContain('Not recording')
        ->and($text)->toContain('Plug not answering on the network')
        ->and($text)->toContain('Since ')
        ->and($page->script(card($s).".querySelector('a[href$=\"/plugs#scan\"]') !== null"))->toBeTrue('no scan hint')
        ->and($page->script('window.__same_page'))->toBe(1);
});

test('as2_3_disconnect_banner_then_reconnect_refreshes', function () {
    $s = $this->seedBrowser(LIVE_THRESHOLD_S);
    $page = openStatus($this, $s);
    $banner = "document.querySelector('[role=status][aria-live]')";
    expect($page->script("{$banner}.textContent"))->toBe('');

    $page->page()->context()->setOffline(true);
    expect($this->pump($page, "{$banner}.textContent.includes('Disconnected')", 5))->not->toBeNull('no disconnected banner');

    $s->plug->set(fn ($p) => $p->powerW = 777.0);
    $page->page()->context()->setOffline(false);
    $back = $this->pump($page, "{$banner}.textContent === '' && ".card($s).".textContent.includes('777 W')", 15);
    expect($back)->not->toBeNull('did not reconnect and show current values: '.$page->script("{$banner}.textContent + ' | ' + ".card($s).'.textContent'))
        ->and($page->script('window.__same_page'))->toBe(1);
});

test('stale_values_marked', function () {
    $s = $this->seedBrowser(LIVE_THRESHOLD_S);
    $page = openStatus($this, $s);

    // No new readings and the recorder stopped: once the last reading is older than the
    // threshold it is no longer shown as live.
    $this->shutdown();
    $start = microtime(true);
    while (microtime(true) - $start < LIVE_THRESHOLD_S + 3 && $page->script(card($s).".textContent.includes('No reading')") !== true) {
        $page->wait(0.25);
    }
    expect($page->script(card($s).'.textContent'))->toContain('No reading')
        ->and($page->script(card($s).".textContent.includes(' s ago')"))->toBeFalse();
});

// 005 SC-003: a plug unplugged while the owner watches shows as not recording, with its cause,
// within the gap threshold plus 3 seconds.
test('f005_sc003_unplugged_plug_shows_not_recording_with_its_cause', function () {
    $s = $this->seedBrowser(LIVE_THRESHOLD_S);
    $page = openStatus($this, $s);

    $s->plug->set(fn ($p) => $p->failure = DriverError::unreachable('unplugged'));
    $took = $this->pump($page, card($s).".dataset.state === 'gap' && ".card($s).".textContent.includes('Plug not answering on the network')", LIVE_THRESHOLD_S + 3);
    expect($took)->not->toBeNull('no gap with its cause within threshold + 3 s: '.$page->script(card($s).'.textContent'))
        ->and($page->script(card($s).'.textContent'))->toContain('Not recording');
});

// 005 SC-004: while connected, live values are never more than 2 s behind the server's latest
// reading: each of several changes reaches the screen within 2 s.
test('f005_sc004_live_values_never_more_than_2s_behind', function () {
    $s = $this->seedBrowser(LIVE_THRESHOLD_S);
    $page = openStatus($this, $s);

    foreach ([1111.0, 555.0, 2048.0] as $watts) {
        $s->plug->set(fn ($p) => $p->powerW = $watts);
        $shown = number_format($watts).' W';
        $took = $this->pump($page, card($s).'.textContent.includes('.json_encode($shown).')', 2.5);
        expect($took)->not->toBeNull("{$shown} not on screen within 2 s: ".$page->script(card($s).'.textContent'))
            ->and($took)->toBeLessThan(2.0, sprintf('%s took %.2f s', $shown, $took));
    }
    expect($page->script('window.__same_page'))->toBe(1);
});
