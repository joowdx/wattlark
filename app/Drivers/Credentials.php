<?php

declare(strict_types=1);

namespace App\Drivers;

/** Vendor login used by a driver. The password is only read through exposePassword(). */
final readonly class Credentials
{
    public function __construct(
        public string $login,
        #[\SensitiveParameter] private string $password,
    ) {}

    /** The only way to read the password: call sites are easy to grep. */
    public function exposePassword(): string
    {
        return $this->password;
    }

    /** @return array<string, string> */
    public function __debugInfo(): array
    {
        return ['login' => $this->login, 'password' => '[redacted]'];
    }
}
