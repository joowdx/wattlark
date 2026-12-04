<?php

declare(strict_types=1);

namespace App\Import;

use Pdo\Sqlite;

/** `VACUUM INTO`: a transactional snapshot of the source; works on a read-only connection (R9). */
final class VacuumInto implements Copier
{
    public function copy(Sqlite $source, string $to): void
    {
        $source->exec('VACUUM INTO '.$source->quote($to));
    }
}
