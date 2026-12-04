<?php

declare(strict_types=1);

// Ported from crates/wattlark-server/src/ui/pages/mod.rs (tests).

use App\Support\SafePath;

test('next_must_be_a_local_path', function () {
    expect(SafePath::next('/shops/1/status?x=1'))->toBe('/shops/1/status?x=1');
    foreach (['//evil', '/\\evil', 'http://x', '', 'evil', "/a\nb", "/a\x7fb", null] as $bad) {
        expect(SafePath::next($bad))->toBe('/', var_export($bad, true));
    }
});

test('encode_keeps_paths_readable', function () {
    expect(SafePath::encode('/shops/1/events?kind=gap&x=a b'))
        ->toBe('/shops/1/events%3Fkind%3Dgap%26x%3Da%20b')
        ->and(SafePath::encode('/é'))->toBe('/%C3%A9');
});
