<?php

declare(strict_types=1);

namespace Tests\Support;

use App\Clock\Clock;
use App\Http\LiveFeed;
use App\Recorder\LiveSnapshot;
use Illuminate\Http\Request;
use Pest\Browser\Api\AwaitableWebpage;
use Pest\Browser\Api\PendingAwaitablePage;
use Pest\Browser\Playwright\Client;

/**
 * Browser tests (port of crates/wattlark-browser-tests/src/lib.rs). The pages are served by
 * pest-plugin-browser's in-process server, so the test's fakes (clock, LAN, free space) are the
 * app's, and the recorder runs in the test: {@see self::pump()} advances the fake clock one
 * second for each real second the browser waits.
 *
 * That server sends a response only once it is complete, so an event stream that stays open
 * would never arrive. {@see self::shortFeed()} makes each stream one pass of the live feed, and
 * {@see self::LIVE_SHIM} stands in for `EventSource`: it asks again every 250 ms, fires `open`
 * on the first answer after a failure and `error` (readyState CONNECTING) while requests fail,
 * as the browser's own does across a cut. `useLiveShop` and the page are the real ones.
 */
trait BrowserHelpers
{
    public const string LIVE_SHIM = <<<'JS'
        (() => {
          class PolledEventSource extends EventTarget {
            static CONNECTING = 0; static OPEN = 1; static CLOSED = 2;
            constructor(url) {
              super();
              this.url = url; this.readyState = 0; this.closed = false; this.failed = true;
              setTimeout(() => this.poll(), 0);
            }
            async poll() {
              if (this.closed) return;
              try {
                const r = await fetch(this.url, { headers: { Accept: 'text/event-stream' }, cache: 'no-store' });
                if (!r.ok) throw new Error(String(r.status));
                const text = await r.text();
                if (this.closed) return;
                if (this.failed) { this.failed = false; this.readyState = 1; this.dispatchEvent(new Event('open')); }
                for (const block of text.split('\n\n')) {
                  let event = 'message'; const data = [];
                  for (const line of block.split('\n')) {
                    if (line.startsWith('event:')) event = line.slice(6).trim();
                    else if (line.startsWith('data:')) data.push(line.slice(5).replace(/^ /, ''));
                  }
                  if (data.length) this.dispatchEvent(new MessageEvent(event, { data: data.join('\n') }));
                }
              } catch {
                if (this.closed) return;
                this.failed = true; this.readyState = 0; this.dispatchEvent(new Event('error'));
              }
              setTimeout(() => this.poll(), 250);
            }
            close() { this.closed = true; this.readyState = 2; }
          }
          window.EventSource = PolledEventSource;
        })();
        JS;

    /** Real seconds the browser waited that the fake clock has not caught up with yet. */
    private float $pumpOwed = 0.0;

    /**
     * The Rust `seed`: owner, shop "Main" with this gap threshold, account, machine "Washer 1"
     * and the fake plug registered on it.
     */
    public function seedBrowser(int $gapThresholdS = 5): object
    {
        $this->withOwner();
        $f = $this->registerPlug();
        $this->api('PATCH', "/api/shops/{$f->shop}", ['gap_threshold_s' => $gapThresholdS])->assertOk();

        return $f;
    }

    /** One pass of the live feed per request, sent whole (see the class comment). */
    public function shortFeed(): void
    {
        $this->app['router']->getRoutes()->match(Request::create('/api/shops/1/live'))->uses(BufferedLiveController::class);
        $this->app->instance(LiveFeed::class, new LiveFeed(
            $this->app->make(LiveSnapshot::class),
            $this->app->make(Clock::class),
            static fn (int $ms) => null,
            maxMs: 0,
        ));
    }

    /** Signs the browser in through the sign-in page and opens `$path`. */
    public function signIn(string $path, bool $live = false): AwaitableWebpage|PendingAwaitablePage
    {
        $page = visit('/login');
        if ($live) {
            $page->page()->context()->addInitScript(self::LIVE_SHIM);
        }

        $page->fill('#login-login', Constants::OWNER_LOGIN)
            ->fill('#login-password', Constants::OWNER_PASSWORD)
            ->click(self::button('Sign in'));
        expect($this->until($page, "location.pathname !== '/login'", 5))
            ->not->toBeNull('not signed in: '.$page->script('document.body.innerText'));

        return $page->navigate($path);
    }

    /**
     * A button by its accessible name. `press('Sign in')` takes the first text match, which on
     * the sign-in page is the heading, not the button.
     */
    public static function button(string $name): string
    {
        return 'internal:role=button[name='.json_encode($name).'s]';
    }

    /** Waits up to `$maxS` real seconds for `$js` to be true; returns the seconds taken, or null. */
    public function until(AwaitableWebpage|PendingAwaitablePage $page, string $js, float $maxS): ?float
    {
        $start = microtime(true);
        while ($page->script($js) !== true) {
            if (microtime(true) - $start >= $maxS) {
                return null;
            }
            $page->wait(0.05);
        }

        return microtime(true) - $start;
    }

    /**
     * Waits until `$js` is true in the page, at most `$maxS` real seconds, stepping the recorder
     * one fake second per real second meanwhile. Returns the real seconds taken, or null.
     */
    public function pump(AwaitableWebpage|PendingAwaitablePage $page, string $js, float $maxS): ?float
    {
        $start = microtime(true);
        $last = $start;
        while (true) {
            if ($page->script($js) === true) {
                return microtime(true) - $start;
            }
            if (microtime(true) - $start >= $maxS) {
                return null;
            }
            $page->wait(0.1);
            $now = microtime(true);
            $this->pumpOwed += $now - $last;
            $last = $now;
            while ($this->pumpOwed >= 1.0) {
                $this->step();
                $this->pumpOwed -= 1.0;
            }
        }
    }

    /**
     * Holds every write request the page sends for `$ms` before it leaves, as on a slow shop
     * network, and counts them in `window.__writes` as "METHOD path".
     */
    public function holdWrites(AwaitableWebpage|PendingAwaitablePage $page, int $ms): void
    {
        $page->script(<<<JS
            (() => {
              if (window.__writes) return;
              window.__writes = [];
              const open = XMLHttpRequest.prototype.open, send = XMLHttpRequest.prototype.send;
              XMLHttpRequest.prototype.open = function (method, url) {
                this.__write = method.toUpperCase() !== 'GET' ? method.toUpperCase() + ' ' + new URL(url, location.href).pathname : null;
                return open.apply(this, arguments);
              };
              XMLHttpRequest.prototype.send = function () {
                if (!this.__write) return send.apply(this, arguments);
                window.__writes.push(this.__write);
                const args = arguments;
                setTimeout(() => send.apply(this, args), {$ms});
              };
            })()
            JS);
    }

    /**
     * Tabs (or Shift+Tabs, when the target comes earlier) until the focus is on the first element
     * matching `$selector` for which the JS predicate `$where` (on `el`) holds.
     */
    public function tabTo(AwaitableWebpage|PendingAwaitablePage $page, string $selector, string $where = 'true', int $max = 80): void
    {
        $target = '[...document.querySelectorAll('.json_encode($selector).')].find(el => '.$where.')';
        $match = "(t => t !== undefined && document.activeElement === t)({$target})";
        $before = "(t => Boolean(t && document.activeElement && t.compareDocumentPosition(document.activeElement) & Node.DOCUMENT_POSITION_FOLLOWING))({$target})";
        for ($i = 0; $i < $max; $i++) {
            if ($page->script($match) === true) {
                return;
            }
            $this->keyboard($page, 'keyboardPress', ['key' => $page->script($before) === true ? 'Shift+Tab' : 'Tab']);
        }
        expect($page->script($match))->toBeTrue("could not Tab to {$selector} ({$where}); at ".$page->script('document.activeElement?.outerHTML.slice(0, 200)').' on '.$page->script('location.pathname'));
    }

    /** Types into the focused element, key by key. */
    public function typeKeys(AwaitableWebpage|PendingAwaitablePage $page, string $text): void
    {
        $this->keyboard($page, 'keyboardType', ['text' => $text]);
    }

    public function enter(AwaitableWebpage|PendingAwaitablePage $page): void
    {
        $this->keyboard($page, 'keyboardPress', ['key' => 'Enter']);
    }

    /** A key on the page's keyboard, wherever the focus is (Playwright `Page.keyboard*`). */
    private function keyboard(AwaitableWebpage|PendingAwaitablePage $page, string $method, array $params): void
    {
        foreach (Client::instance()->execute(self::guidOf($page->page()), $method, $params) as $message) {
            expect($message['error'] ?? null)->toBeNull(json_encode($message));
        }
    }

    /**
     * The browser's cookies for this page, HttpOnly ones included.
     *
     * @return list<array{name: string, value: string}>
     */
    public function cookies(AwaitableWebpage|PendingAwaitablePage $page): array
    {
        $guid = self::guidOf($page->page()->context());
        foreach (Client::instance()->execute($guid, 'cookies', ['urls' => []]) as $message) {
            if (isset($message['result']['cookies'])) {
                return $message['result']['cookies'];
            }
        }

        return [];
    }

    /**
     * Slows the page's CPU by `$rate` through the Chrome DevTools protocol (Emulation
     * `setCPUThrottlingRate`), as on the shop-class machine of R24.
     */
    public function throttleCpu(AwaitableWebpage|PendingAwaitablePage $page, int $rate): void
    {
        $context = self::guidOf($page->page()->context());
        $session = null;
        foreach (Client::instance()->execute($context, 'newCDPSession', ['page' => ['guid' => self::guidOf($page->page())]]) as $message) {
            $session = $message['result']['session']['guid'] ?? $session;
        }
        expect($session)->not->toBeNull('no CDP session');
        foreach (Client::instance()->execute($session, 'send', ['method' => 'Emulation.setCPUThrottlingRate', 'params' => ['rate' => $rate]]) as $message) {
            expect($message['error'] ?? null)->toBeNull(json_encode($message));
        }
    }

    private static function guidOf(object $o): string
    {
        return (fn () => $this->guid)->call($o);
    }
}
