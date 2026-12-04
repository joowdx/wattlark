<?php

declare(strict_types=1);

namespace App\Import;

use Pdo\Sqlite;

/** Writes a consistent copy of the open source database to a new file (`wattlark:import` step 3). */
interface Copier
{
    /** `$to` must not exist; on failure it may be left behind for the caller to remove. */
    public function copy(Sqlite $source, string $to): void;
}
