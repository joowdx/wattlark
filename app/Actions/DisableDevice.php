<?php

declare(strict_types=1);

namespace App\Actions;

use App\Actions\Concerns\SwitchesDevice;
use App\Store\Device;

/** `POST /api/devices/{id}/disable` (Rust `api::devices::disable`). */
final class DisableDevice
{
    use SwitchesDevice;

    public function handle(int $actor, int $id): Device
    {
        return $this->switch($actor, $id, false);
    }
}
