<?php

namespace Tests\Support;

use App\Actions\FreeSpace;
use App\Clock\Clock;
use App\Clock\FakeClock;
use App\Drivers\Fake\FakeDriver;
use App\Drivers\Fake\FakeLan;
use App\Drivers\Fake\FakePlug;
use App\Drivers\Fake\PlugState;
use App\Drivers\Registry;
use Illuminate\Testing\TestResponse;

/**
 * Calls the JSON API as the signed-in owner, from the loopback address unless told otherwise
 * (port of `TestApp::call`, `call_from`, `setup`, `login`, `with_owner`, `create_shop`, …).
 *
 * Every feature test runs on a FakeClock (`ManualClock::now()`), a Registry over a FakeLan and a
 * fake free-space reading of 1 TB, as `TestApp::new` does. They survive `restartApp()` when
 * `bindFakes()` is called again. Recorder helpers (`settle`, `step`, `runSecs`) live in
 * RecorderHarness.
 */
trait ApiHelpers
{
    protected ?string $sessionCookie = null;

    protected ?FakeClock $fakeClock = null;

    protected ?FakeLan $fakeLan = null;

    /** @var (FreeSpace&object{bytes: ?int})|null */
    protected ?FreeSpace $fakeFree = null;

    /** Run by Laravel's setUpTraits for every test that uses this trait. */
    protected function setUpApiHelpers(): void
    {
        $this->fakeClock ??= FakeClock::now();
        $this->fakeLan ??= new FakeLan;
        $this->fakeFree ??= new class implements FreeSpace
        {
            /** Null makes reading the free space fail (Rust `FakeFree::UNREADABLE`). */
            public ?int $bytes = 1_000_000_000_000;

            public function freeBytes(): ?int
            {
                return $this->bytes;
            }
        };
        $this->bindFakes();
    }

    /** Binds the test's clock, LAN and free space into the (possibly restarted) app. */
    public function bindFakes(): void
    {
        $this->app->instance(Clock::class, $this->fakeClock);
        $this->app->instance(Registry::class, $this->fakeLan->registry());
        $this->app->instance(FreeSpace::class, $this->fakeFree);
    }

    public function clock(): FakeClock
    {
        return $this->fakeClock;
    }

    public function lan(): FakeLan
    {
        return $this->fakeLan;
    }

    public function now(): int
    {
        return $this->fakeClock->wallMs();
    }

    /**
     * Lets `$ms` pass: the FakeClock and Laravel's clock (the login RateLimiter and the cache
     * expire on Carbon time).
     */
    public function advance(int $ms): void
    {
        $this->fakeClock->advance($ms);
        $this->travel($ms)->milliseconds();
    }

    /**
     * @param  string|false|null  $cookie  null: the signed-in owner's session; false: none; a
     *                                     string: that raw `wl_session` value
     */
    public function api(string $method, string $path, ?array $body = null, string $from = Constants::LOCAL_IP, array $headers = [], string|false|null $cookie = null): TestResponse
    {
        $server = ['REMOTE_ADDR' => $from, 'HTTP_ACCEPT' => 'application/json'];
        foreach ($headers as $k => $v) {
            $server['HTTP_'.strtoupper(str_replace('-', '_', $k))] = $v;
        }
        $cookie ??= $this->sessionCookie ?? false;
        $cookies = $cookie === false ? [] : ['wl_session' => $cookie];
        $content = $body === null ? null : json_encode($body === [] ? new \stdClass : $body);
        if ($content !== null) {
            $server['CONTENT_TYPE'] = 'application/json';
        }

        return $this->call($method, $path, [], $cookies, [], $server, $content);
    }

    /** `call_from(peer, None, …)`: no session cookie. */
    public function anonymous(string $method, string $path, string $from = Constants::LOCAL_IP): TestResponse
    {
        return $this->api($method, $path, null, $from, cookie: false);
    }

    public function apiGet(string $path): TestResponse
    {
        return $this->api('GET', $path);
    }

    public function apiPost(string $path, array $body = []): TestResponse
    {
        return $this->api('POST', $path, $body);
    }

    public function apiPatch(string $path, array $body = []): TestResponse
    {
        return $this->api('PATCH', $path, $body);
    }

    public function apiPut(string $path, array $body = []): TestResponse
    {
        return $this->api('PUT', $path, $body);
    }

    /**
     * Opens an event stream as the signed-in owner (Rust `TestApp::stream`). The LiveFeed it
     * binds hands control back to the test at every poll; `$onSleep(ms)` runs first (see
     * SseStream).
     */
    public function stream(string $path, ?\Closure $onSleep = null, int $maxMs = 600_000): SseStream
    {
        SseStream::bindFeed($this->app, $onSleep, maxMs: $maxMs);

        return new SseStream($this->apiGet($path));
    }

    public function setupOwner(string $login = Constants::OWNER_LOGIN, string $password = Constants::OWNER_PASSWORD, string $from = Constants::LOCAL_IP): TestResponse
    {
        return $this->api('POST', '/api/setup', ['login' => $login, 'password' => $password], $from, cookie: false);
    }

    public function login(string $login = Constants::OWNER_LOGIN, string $password = Constants::OWNER_PASSWORD): TestResponse
    {
        return $this->api('POST', '/api/login', ['login' => $login, 'password' => $password], cookie: false);
    }

    /** A fresh server with the owner set up and signed in. */
    public function withOwner(): static
    {
        $r = $this->setupOwner();
        $r->assertStatus(201);
        $this->sessionCookie = $r->getCookie('wl_session', false)?->getValue();

        return $this;
    }

    public function ownerId(): int
    {
        return $this->scalar('SELECT min(id) FROM users');
    }

    public function createShop(string $name): int
    {
        $r = $this->apiPost('/api/shops', ['name' => $name, 'time_zone' => 'Asia/Manila']);
        expect($r->status())->toBe(201, $r->getContent());

        return $r->json('id');
    }

    public function createAccount(int $shop, string $login, string $password): int
    {
        $r = $this->apiPost("/api/shops/$shop/accounts", ['vendor' => 'tplink', 'login' => $login, 'password' => $password]);
        expect($r->status())->toBe(201, $r->getContent());

        return $r->json('id');
    }

    public function createMachine(int $shop, string $name): int
    {
        $r = $this->apiPost("/api/shops/$shop/machines", ['name' => $name, 'kind' => 'washer']);
        expect($r->status())->toBe(201, $r->getContent());

        return $r->json('id');
    }

    /** Puts a fake plug on the LAN and returns it. */
    public function addPlug(string $ip, string $mac): FakePlug
    {
        return $this->fakeLan->add($ip, new PlugState($mac, Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD));
    }

    /** Registers a device after a scan, optionally on a machine. */
    public function register(int $shop, int $account, string $mac, ?int $machine): TestResponse
    {
        return $this->apiPost("/api/shops/$shop/devices", [
            'mac' => $mac,
            'driver' => FakeDriver::DRIVER,
            'account_id' => $account,
            'machine_id' => $machine,
        ]);
    }

    public function scan(int $shop, int $account): TestResponse
    {
        return $this->apiPost("/api/shops/$shop/scan", ['account_id' => $account]);
    }

    /**
     * Shop "Main", account, machine "Washer 1", one plug found by a scan and registered to it.
     *
     * @return object{shop: int, account: int, machine: int, device: int, plug: FakePlug}
     */
    public function registerPlug(): object
    {
        $shop = $this->createShop('Main');
        $account = $this->createAccount($shop, Constants::TAPO_LOGIN, Constants::TAPO_PASSWORD);
        $machine = $this->createMachine($shop, 'Washer 1');
        $plug = $this->addPlug(Constants::PLUG_IP, Constants::PLUG_MAC);
        $r = $this->scan($shop, $account);
        expect($r->status())->toBe(200, $r->getContent());
        $r = $this->register($shop, $account, Constants::PLUG_MAC, $machine);
        expect($r->status())->toBe(201, $r->getContent());

        return (object) ['shop' => $shop, 'account' => $account, 'machine' => $machine, 'device' => $r->json('id'), 'plug' => $plug];
    }

    /**
     * The keys of a decoded JSON object, sorted (the Rust tests' `keys()`).
     *
     * @return list<string>
     */
    public function keysOf(mixed $object): array
    {
        $k = array_keys((array) $object);
        sort($k, SORT_STRING);

        return $k;
    }

    public function scalar(string $sql, array $bindings = []): int
    {
        return (int) array_values((array) \DB::selectOne($sql, $bindings))[0];
    }

    public function countRows(string $table): int
    {
        return $this->scalar("SELECT COUNT(*) FROM \"$table\"");
    }
}
