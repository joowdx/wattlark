<?php

declare(strict_types=1);

namespace App\Secrets;

use RuntimeException;

/** The stored password cannot be decrypted with this master key (compat.md section 3). */
final class DecryptError extends RuntimeException
{
    public function __construct()
    {
        parent::__construct('the stored password cannot be decrypted with this master key');
    }
}
