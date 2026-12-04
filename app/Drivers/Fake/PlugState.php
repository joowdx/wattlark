<?php

declare(strict_types=1);

namespace App\Drivers\Fake;

use App\Drivers\DriverError;
use InvalidArgumentException;

/** What a fake plug reports and how it behaves when polled. Mutable; tests change it live. */
final class PlugState
{
    /** Canonical form AA:BB:CC:DD:EE:FF. */
    public string $mac;

    public string $model = FakeDriver::MODEL;

    public bool $relayOn = true;

    public int $onTimeS = 1000;

    public float $powerW = 2.0;

    public ?float $voltageV = 230.0;

    public ?float $currentA = 0.01;

    /** Rust `Behaviour`: null is Behaviour::Ok, an error is Behaviour::Fail(error). */
    public ?DriverError $failure = null;

    /** Successful + failed polls (info and read calls), for assertions. */
    public int $calls = 0;

    public function __construct(
        string $mac,
        public string $login,
        #[\SensitiveParameter] public string $password,
    ) {
        $this->mac = self::parseMac($mac);
    }

    /**
     * Port of wattlark_core::Mac parse + Display: accepts aa:bb:cc:dd:ee:ff, AA-BB-CC-DD-EE-FF and
     * aabbccddeeff in any case. Rust panics ("valid MAC") on a bad value; this throws instead.
     */
    private static function parseMac(string $mac): string
    {
        $t = trim($mac);
        if (strlen($t) === 17 && ($t[2] === ':' || $t[2] === '-')) {
            $parts = explode($t[2], $t);
            $ok = count($parts) === 6 && array_all($parts, fn (string $p): bool => strlen($p) === 2);
            $hex = $ok ? implode('', $parts) : '';
        } else {
            $hex = strlen($t) === 12 ? $t : '';
        }
        if ($hex === '' || ! ctype_xdigit($hex)) {
            throw new InvalidArgumentException("valid MAC: not a MAC address: \"{$mac}\"");
        }

        return implode(':', str_split(strtoupper($hex), 2));
    }
}
