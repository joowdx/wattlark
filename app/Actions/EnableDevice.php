<?php

declare(strict_types=1);

namespace App\Actions;

use App\Actions\Concerns\SwitchesDevice;
use App\Store\Device;

/** `POST /api/devices/{id}/enable` (Rust `api::devices::enable`). */
final class EnableDevice
{
    use SwitchesDevice;

    public function handle(int $actor, int $id): Device
    {
        return $this->switch($actor, $id, true);
    }
}
