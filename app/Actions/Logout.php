<?php

declare(strict_types=1);

namespace App\Actions;

/** Ends the session the cookie names (Rust `api::auth::logout`). An open live stream survives. */
final readonly class Logout
{
    public function __construct(private Sessions $sessions) {}

    public function handle(?string $token): void
    {
        if ($token !== null && $token !== '') {
            $this->sessions->delete($token);
        }
    }
}
