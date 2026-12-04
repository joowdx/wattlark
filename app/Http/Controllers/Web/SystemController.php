<?php

declare(strict_types=1);

namespace App\Http\Controllers\Web;

use App\Actions\FreeSpace;
use App\Actions\StorageEstimate;
use App\Actions\VerifyAudit;
use App\Clock\Clock;
use App\Http\Middleware\OwnerSession;
use App\Store\Audit;
use App\Store\AuditRow;
use App\Store\Shops;
use App\Support\Labels;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Inertia\Response;

/**
 * The system page (005 AS5-1 to AS5-3; Rust `ui::pages::system`): storage and its estimate, the
 * change-history check, and the history itself, newest first, 50 a page, "Older" carrying
 * `before_seq`. Checking works while the history is broken, so it is outside AuditOk.
 */
final class SystemController extends WebController
{
    public const int PAGE = 50;

    /** Keys of a history entry never shown, whatever an entry holds. */
    private const array HIDDEN = ['password', 'ciphertext', 'nonce', 'password_hash'];

    private const string VERIFIED = 'system.verify';

    public function show(Request $request, FreeSpace $free, Clock $clock, VerifyAudit $verify): Response
    {
        $db = $this->store->reader();
        $storage = StorageEstimate::estimate($db, $free, $clock->wallMs());
        $before = self::positive((string) $request->query('before_seq', ''));

        $shops = Shops::list($db);
        $zones = [];
        foreach ($shops as $s) {
            $zones[$s->id] = $s->timeZone;
        }
        $fallback = $shops[0]->timeZone ?? 'UTC';
        $me = $request->attributes->get(OwnerSession::ATTRIBUTE);

        $entries = Audit::list($db, self::PAGE, $before);
        $last = end($entries);
        $older = $last !== false && count($entries) === self::PAGE && $last->seq > 1 ? $last->seq : null;

        /** @var array{ok: bool, entries: ?int, first_bad_seq: ?int}|null $verified */
        $verified = $request->session()->get(self::VERIFIED);

        return Inertia::render('System', [
            'storage' => [
                'free' => $storage['free_bytes'] === null ? 'Cannot be read' : self::bytes($storage['free_bytes']),
                'per_day' => $storage['bytes_per_day'] === 0 ? 'Not measured yet' : self::bytes($storage['bytes_per_day']).' a day',
                'days_left' => $storage['days_left'] === null
                    ? 'Not known yet'
                    : sprintf('About %d days', max(0, (int) floor($storage['days_left']))),
                'low' => $storage['low'],
            ],
            'audit_ok' => $verify->ok(),
            'verify' => $verified,
            'history' => array_map(static fn (AuditRow $e): array => [
                'seq' => $e->seq,
                'ts_ms' => $e->tsMs,
                'time_zone' => $zones[$e->shopId] ?? $fallback,
                'who' => match (true) {
                    $e->actorUserId === null => 'Server',
                    $e->actorUserId === ($me['id'] ?? null) => $me['login'],
                    default => "User #{$e->actorUserId}",
                },
                'what' => self::what($e),
            ], $entries),
            'older_before_seq' => $older,
            'newest' => $before !== null,
        ]);
    }

    /** Walks the chain again; the result is shown once on the page this redirects to. */
    public function verify(Request $request, VerifyAudit $verify): RedirectResponse
    {
        $v = $verify->handle();
        $request->session()->flash(self::VERIFIED, [
            'ok' => $v->ok,
            'entries' => $v->ok ? $v->entries : null,
            'first_bad_seq' => $v->ok ? null : $v->firstBadSeq,
        ]);

        return redirect('/system', 303);
    }

    /** "Machine #5 added — kind: washer, name: Washer 60". */
    private static function what(AuditRow $e): string
    {
        $s = sprintf('%s #%d %s', Labels::auditEntity($e->entity), $e->entityId, Labels::auditAction($e->action));
        if ($e->data instanceof \stdClass) {
            $data = get_object_vars($e->data);
            ksort($data, SORT_STRING);
            $parts = [];
            foreach ($data as $k => $v) {
                $k = (string) $k;
                foreach (self::HIDDEN as $h) {
                    if (str_contains($k, $h)) {
                        continue 2;
                    }
                }
                $parts[] = str_replace('_', ' ', $k).': '.self::valueText($v);
            }
            if ($parts !== []) {
                $s .= ' — '.implode(', ', $parts);
            }
        }

        return $s;
    }

    private static function valueText(mixed $v): string
    {
        return match (true) {
            is_string($v) => $v,
            $v === null => 'none',
            default => (string) json_encode($v, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_PRESERVE_ZERO_FRACTION),
        };
    }

    /** Units of 1000 with one decimal; plain bytes below 1 KB. */
    private static function bytes(int $n): string
    {
        $units = ['B', 'KB', 'MB', 'GB', 'TB'];
        $v = (float) $n;
        $u = 0;
        while ($v >= 1000.0 && $u < count($units) - 1) {
            $v /= 1000.0;
            $u++;
        }

        return $u === 0 ? "{$n} B" : sprintf('%.1f %s', $v, $units[$u]);
    }

    private static function positive(string $v): ?int
    {
        $v = trim($v);

        return ctype_digit($v) && strlen($v) < 19 && (int) $v > 0 ? (int) $v : null;
    }
}
