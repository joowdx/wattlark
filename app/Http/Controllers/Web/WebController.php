<?php

declare(strict_types=1);

namespace App\Http\Controllers\Web;

use App\Http\Middleware\OwnerSession;
use App\Store\Device;
use App\Store\Devices;
use App\Store\Shop;
use App\Store\Shops;
use App\Store\Store;
use Illuminate\Http\Request;
use Symfony\Component\HttpKernel\Exception\NotFoundHttpException;

/** The owner screens' shared lookups: an unknown shop or record is the `Error` page with 404. */
abstract class WebController
{
    public function __construct(protected readonly Store $store) {}

    protected function shop(string $raw): Shop
    {
        return Shops::get($this->store->reader(), self::id($raw)) ?? throw new NotFoundHttpException;
    }

    protected function device(string $raw): Device
    {
        return Devices::get($this->store->reader(), self::id($raw)) ?? throw new NotFoundHttpException;
    }

    protected static function id(string $raw): int
    {
        return ctype_digit($raw) && strlen($raw) < 19 ? (int) $raw : throw new NotFoundHttpException;
    }

    protected static function owner(Request $request): int
    {
        return OwnerSession::id($request);
    }

    /** A form's optional id: empty is none. */
    protected static function optId(Request $request, string $field): ?int
    {
        $v = trim((string) $request->input($field, ''));

        return $v === '' ? null : (ctype_digit($v) ? (int) $v : -1);
    }
}
