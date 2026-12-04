<?php

declare(strict_types=1);

namespace Tests\Support;

use App\Actions\Refusal;
use App\Http\Middleware\HandleInertiaRequests;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Route;
use Illuminate\Testing\TestResponse;
use Inertia\Inertia;
use RuntimeException;

/**
 * Browser-like requests to the owner screens: the owner's `wl_session` (after `withOwner()`) and
 * the `wl_flash` cookie of the last response are sent back, as a browser would.
 */
trait WebHelpers
{
    protected ?string $flashCookie = null;

    /**
     * @param  array<string, mixed>  $data  form fields
     * @param  array<string, string>  $headers
     */
    public function web(string $method, string $path, array $data = [], array $headers = [], bool $inertia = false, string $from = Constants::LOCAL_IP): TestResponse
    {
        $server = ['REMOTE_ADDR' => $from, 'HTTP_ACCEPT' => 'text/html,application/xhtml+xml'];
        if ($inertia) {
            $server['HTTP_X_INERTIA'] = 'true';
            $server['HTTP_X_REQUESTED_WITH'] = 'XMLHttpRequest';
            $server['HTTP_X_INERTIA_VERSION'] = (string) $this->app->make(HandleInertiaRequests::class)->version(Request::create('/'));
        }
        foreach ($headers as $k => $v) {
            $server['HTTP_'.strtoupper(str_replace('-', '_', $k))] = $v;
        }
        $cookies = [];
        if ($this->sessionCookie !== null) {
            $cookies['wl_session'] = $this->sessionCookie;
        }
        if ($this->flashCookie !== null) {
            $cookies['wl_flash'] = $this->flashCookie;
        }

        $r = $this->call($method, $path, $data, $cookies, [], $server);
        $flash = $r->getCookie('wl_flash', false);
        if ($flash !== null) {
            $this->flashCookie = $flash->getValue();
        }

        return $r;
    }

    /**
     * Test-only routes behind the owner screens' middleware, standing in for the pages that do not
     * exist yet: each renders the `Error` component with `status` 200 and `message` "probe".
     */
    public function probeRoutes(): void
    {
        $this->withoutVite();
        $probe = fn () => Inertia::render('Error', ['status' => 200, 'message' => 'probe']);
        Route::middleware(['web', 'owner:web'])->prefix('_probe')->group(function () use ($probe): void {
            Route::get('/page', $probe);
            Route::get('/shops/{shop}/page', $probe);
            Route::match(['POST', 'PUT', 'PATCH', 'DELETE'], '/flash', fn () => redirect('/_probe/page', 303)->with('success', 'Saved.'));
            Route::post('/form', fn () => throw Refusal::invalid('name', 'That name is already used.'));
            Route::patch('/conflict', fn () => throw Refusal::conflict('device_assigned_elsewhere', 'the plug is on Washer 2'));
            Route::get('/refused', fn () => throw Refusal::notFound());
            Route::get('/boom', fn () => throw new RuntimeException('secret detail /var/data'));
            Route::get('/forbidden', fn () => abort(403));
            Route::post('/validate', fn (Request $r) => $r->validate(['name' => 'required|min:50']));
        });
    }

    /**
     * The Inertia page object: the JSON body of an `X-Inertia` visit, or the root view's
     * `<script data-page type="application/json">` on a first load.
     *
     * @return array<string, mixed>
     */
    public function pageOf(TestResponse $r): array
    {
        if ($r->headers->get('X-Inertia') === 'true') {
            return $r->json();
        }
        $html = (string) $r->getContent();
        expect(preg_match('#<script data-page="app" type="application/json">(.*?)</script>#s', $html, $m))->toBe(1, $html);

        return json_decode($m[1], true, flags: JSON_THROW_ON_ERROR);
    }
}
