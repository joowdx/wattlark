<?php

declare(strict_types=1);

// 006 US1-AS1 and US2-AS1: every acceptance scenario of specs 001 and 005 has a Laravel test
// under its own ID. That each one passes is the run of those tests; this checks none is left out.

use App\Console\Commands\Parity;

/** @return array<string, list<string>> spec-prefixed ID => the test names that carry it */
function testsById(): array
{
    $byId = [];
    $files = new RecursiveIteratorIterator(new RecursiveDirectoryIterator(base_path('tests'), FilesystemIterator::SKIP_DOTS));
    foreach ($files as $file) {
        if (! str_ends_with($file->getFilename(), 'Test.php')) {
            continue;
        }
        preg_match_all('/^\s*(?:test|it)\(\s*\'([^\']+)\'/m', file_get_contents($file->getPathname()), $m);
        foreach ($m[1] as $name) {
            if (($id = Parity::idOf($name)) !== null) {
                $byId[$id][] = $name;
            }
        }
    }

    return $byId;
}

/** @return list<string> the acceptance IDs of spec `$spec`, prefixed with it */
function acceptanceIds(string $spec): array
{
    $ids = Parity::specIds(file_get_contents(glob(base_path("specs/{$spec}-*/spec.md"))[0]));

    return array_values(array_map(fn ($id) => "{$spec}/{$id}", array_filter($ids, fn ($id) => ! str_starts_with($id, 'SC-'))));
}

test('f006_us1_as1_every_001_acceptance_id_has_a_test', function () {
    $ids = acceptanceIds('001');
    expect($ids)->not->toBeEmpty()
        ->and(array_values(array_diff($ids, array_keys(testsById()))))->toBe([]);
});

test('f006_us2_as1_every_005_acceptance_id_has_a_test', function () {
    $ids = acceptanceIds('005');
    expect($ids)->not->toBeEmpty()
        ->and(array_values(array_diff($ids, array_keys(testsById()))))->toBe([]);
});
