<?php

declare(strict_types=1);

namespace App\Drivers\Tapo;

use Amp\Cancellation;

/** One logged-in session with a Tapo device. Every failure is a TapoError. */
interface TapoTransport
{
    public const string GET_DEVICE_INFO = 'get_device_info';

    public const string GET_ENERGY_METER_DATA = 'get_emeter_data';

    /**
     * Finds out the protocol and logs in.
     *
     * @throws TapoError
     */
    public function connect(Cancellation $cancellation): void;

    /**
     * Sends one request with null params and returns its result object.
     *
     * @return array<string, mixed>
     *
     * @throws TapoError
     */
    public function request(string $method, Cancellation $cancellation): array;
}
