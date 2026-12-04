<?php

declare(strict_types=1);

/*
 * Writes resources/js/lib/zoneAbbreviations.json: the tzdb abbreviation of every zone at each of
 * its UTC offsets since 2000, letters only (`PST`, `EDT`). The browser's Intl gives `GMT+8` for
 * Asia/Manila where the 005 server (chrono-tz) and PHP say `PST`; this table keeps the screens'
 * labels the same (005 FR-014). Zones whose tzdb abbreviation is numeric (`+04`) are left out: the
 * client writes those from the offset. Re-run after a tzdata update:
 *
 *     php build/zone-abbreviations.php
 */
$from = (new DateTimeImmutable('2000-01-01T00:00:00Z'))->getTimestamp();
$to = (new DateTimeImmutable('2038-01-01T00:00:00Z'))->getTimestamp();

$out = [];
foreach (DateTimeZone::listIdentifiers() as $name) {
    $map = [];
    foreach ((new DateTimeZone($name))->getTransitions($from, $to) as $t) {
        $abbr = (string) $t['abbr'];
        if (preg_match('/^[A-Za-z]+$/', $abbr) === 1) {
            // Later periods win: the table describes the zone as it is now.
            $map[(string) intdiv((int) $t['offset'], 60)] = $abbr;
        }
    }
    if ($map !== []) {
        ksort($map, SORT_NUMERIC);
        $out[$name] = (object) $map;
    }
}
ksort($out);

$path = dirname(__DIR__).'/resources/js/lib/zoneAbbreviations.json';
file_put_contents($path, json_encode($out, JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR)."\n");
fwrite(STDOUT, sprintf("%d zones written to %s\n", count($out), $path));
