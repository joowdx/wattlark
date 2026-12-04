<?php

declare(strict_types=1);

namespace App\Http\Controllers\Web;

use App\Clock\Clock;
use App\Domain\EventKind;
use App\Domain\GapCause;
use App\Store\Devices;
use App\Store\EventRow;
use App\Store\Events;
use App\Store\Machines;
use App\Support\ShopTime;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Symfony\Component\HttpFoundation\Response;

/**
 * The events list (005 AS4-1 to AS4-3; Rust `ui::pages::events`): a `GET` filter form in the
 * shop's local dates, newest first, 100 a page, "Older" carrying `before_id`. A bad date is a
 * 400 with the reason beside its field and the typed values kept.
 */
final class EventsController extends WebController
{
    public const int PAGE = 100;

    private const array FILTERS = ['machine_id', 'kind', 'cause', 'from', 'to'];

    public function __invoke(Request $request, string $shop, Clock $clock): Response
    {
        $shop = $this->shop($shop);
        $db = $this->store->reader();
        $filters = [];
        foreach (self::FILTERS as $k) {
            $filters[$k] = trim((string) $request->query($k, ''));
        }

        $fields = [];
        $from = $filters['from'] === '' ? null : ShopTime::date($filters['from']);
        if ($filters['from'] !== '' && $from === null) {
            $fields['from'] = 'Enter a date as YYYY-MM-DD.';
        }
        $to = $filters['to'] === '' ? null : ShopTime::date($filters['to']);
        if ($filters['to'] !== '' && $to === null) {
            $fields['to'] = 'Enter a date as YYYY-MM-DD.';
        }
        if ($from !== null && $to !== null && $to < $from) {
            $fields['to'] = 'The end date must be on or after the start date.';
        }

        $machines = Machines::list($db, $shop->id);
        $events = [];
        $older = null;
        if ($fields === []) {
            [$fromMs, $toMs] = ShopTime::localDateRangeMs($from, $to, $shop->timeZone);
            $rows = Events::list(
                $db,
                $shop->id,
                machine: self::positive($filters['machine_id']),
                kind: EventKind::tryFrom($filters['kind'])?->value,
                cause: GapCause::tryFrom($filters['cause'])?->value,
                fromMs: $fromMs,
                toMs: $toMs,
                beforeId: self::positive((string) $request->query('before_id', '')),
                limit: self::PAGE,
            );
            if (count($rows) === self::PAGE) {
                $older = end($rows)->id;
            }
            $names = [];
            foreach ($machines as $m) {
                $names[$m->id] = $m->name;
            }
            $macs = [];
            foreach (Devices::list($db, $shop->id) as $d) {
                $macs[$d->id] = $d->mac;
            }
            $events = array_map(static fn (EventRow $e): array => [
                'id' => $e->id, 'kind' => $e->kind, 'cause' => $e->cause,
                'machine_id' => $e->machineId, 'device_id' => $e->deviceId,
                'place' => $names[$e->machineId] ?? (isset($macs[$e->deviceId]) ? "Plug {$macs[$e->deviceId]}" : 'Whole shop'),
                'started_ms' => $e->startedMs, 'ended_ms' => $e->endedMs, 'detail' => $e->detail,
            ], $rows);
        }

        return Inertia::render('Events', [
            'events' => $events,
            'filters' => $filters,
            'fields' => $fields,
            'machines' => array_map(static fn ($m): array => ['id' => $m->id, 'name' => $m->name], $machines),
            'older_before_id' => $older,
            'newest' => self::positive((string) $request->query('before_id', '')) !== null,
            'time_zone' => $shop->timeZone,
            'server_now_ms' => $clock->wallMs(),
        ])->toResponse($request)->setStatusCode($fields === [] ? 200 : 400);
    }

    private static function positive(string $v): ?int
    {
        $v = trim($v);

        return ctype_digit($v) && strlen($v) < 19 && (int) $v > 0 ? (int) $v : null;
    }
}
