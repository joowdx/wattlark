<?php

declare(strict_types=1);

namespace App\Http\Middleware;

use App\Actions\FreeSpace;
use App\Actions\Sessions;
use App\Actions\StorageEstimate;
use App\Actions\VerifyAudit;
use App\Clock\Clock;
use App\Store\Account;
use App\Store\Accounts;
use App\Store\Shop;
use App\Store\Shops;
use App\Store\Store;
use App\Support\Labels;
use Illuminate\Http\Request;
use Inertia\Middleware;
use Symfony\Component\HttpKernel\Exception\NotFoundHttpException;

/**
 * The shared props of every owner screen (contracts/ui-pages.md "Shared props"). A route with
 * `{shop}` is checked here: an unknown shop is the `Error` page with `404`, and a known one
 * becomes the last shop opened, current on pages without a shop.
 */
final class HandleInertiaRequests extends Middleware
{
    /** The flash-session key of the last shop opened (an id, nothing about the owner). */
    public const string LAST_SHOP = 'last_shop';

    protected $rootView = 'app';

    public function __construct(
        private readonly Sessions $sessions,
        private readonly Store $store,
        private readonly VerifyAudit $verify,
        private readonly FreeSpace $free,
        private readonly Clock $clock,
    ) {}

    /** @return array<string, mixed> */
    public function share(Request $request): array
    {
        $owner = $this->owner($request);
        $shops = $owner === null ? [] : Shops::list($this->store->reader());
        $current = $owner === null ? null : $this->currentShop($request, $shops);

        return [
            ...parent::share($request),
            'owner' => $owner === null ? null : ['id' => $owner['id'], 'login' => $owner['login']],
            'shops' => array_map(
                static fn (Shop $s): array => ['id' => $s->id, 'name' => $s->name, 'time_zone' => $s->timeZone],
                $shops,
            ),
            'currentShop' => $current === null ? null : [
                'id' => $current->id,
                'name' => $current->name,
                'time_zone' => $current->timeZone,
                'gap_threshold_s' => $current->gapThresholdS,
            ],
            'banners' => fn (): array => $owner === null ? [] : $this->banners($current),
            'flash' => fn (): array => [
                'success' => $request->session()->get('success'),
                'error' => $request->session()->get('error'),
            ],
        ];
    }

    /** @return array<string, callable> */
    public function shareOnce(Request $request): array
    {
        return ['labels' => static fn (): array => Labels::shared()];
    }

    /** @return array{id: int, login: string, role: string}|null */
    private function owner(Request $request): ?array
    {
        $owner = $request->attributes->get(OwnerSession::ATTRIBUTE);
        if (is_array($owner)) {
            return $owner;
        }
        $token = OwnerSession::token($request);

        return $token === null ? null : $this->sessions->owner($token);
    }

    /** @param list<Shop> $shops */
    private function currentShop(Request $request, array $shops): ?Shop
    {
        $byId = [];
        foreach ($shops as $s) {
            $byId[$s->id] = $s;
        }
        $param = $request->route('shop');
        if ($param !== null) {
            $id = is_string($param) && ctype_digit($param) ? (int) $param : null;
            if ($id === null || ! isset($byId[$id])) {
                throw new NotFoundHttpException;
            }
            $request->session()->put(self::LAST_SHOP, $id);

            return $byId[$id];
        }
        $last = $request->session()->get(self::LAST_SHOP);

        return $byId[is_int($last) ? $last : -1] ?? ($shops[0] ?? null);
    }

    /**
     * 005 FR-015, AS2-5: a broken change history, low storage (estimated as `/api/health` does)
     * and accounts of the current shop whose password the plugs refused.
     *
     * @return list<array{kind: string, text: string, href?: string}>
     */
    private function banners(?Shop $shop): array
    {
        $banners = [];
        if (! $this->verify->ok()) {
            $banners[] = [
                'kind' => 'audit_broken',
                'text' => 'The change history failed verification, so changes are refused.',
                'href' => '/system',
            ];
        }
        $storage = StorageEstimate::estimate($this->store->reader(), $this->free, $this->clock->wallMs());
        if ($storage['low']) {
            $days = $storage['days_left'];
            $banners[] = [
                'kind' => 'storage_low',
                'text' => $days === null
                    ? 'Storage is running low.'
                    : sprintf('Storage is running low: about %d days of readings still fit on the disk.', max(0, (int) floor($days))),
                'href' => '/system',
            ];
        }
        if ($shop !== null) {
            foreach (Accounts::list($this->store->reader(), $shop->id) as $a) {
                /** @var Account $a */
                if ($a->status === 'needs_password') {
                    $banners[] = [
                        'kind' => 'needs_password',
                        'text' => "The plugs refused the password of account {$a->login}, so its plugs are not recording.",
                        'href' => "/shops/{$shop->id}/accounts#account-{$a->id}",
                    ];
                }
            }
        }

        return $banners;
    }
}
