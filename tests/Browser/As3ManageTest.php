<?php

declare(strict_types=1);

// T085 (browser half): 005 US3 in a real browser: moving a plug held by another machine asks
// first and then moves it. The feature half is tests/Feature/Ui/As3ManageTest.php.

test('as3_2_move_plug_through_the_confirm_in_the_browser', function () {
    $s = $this->seedBrowser();
    $b = $this->createMachine($s->shop, 'Washer 2');
    $page = $this->signIn("/shops/{$s->shop}/machines");

    $page->click("#machine-{$b} >> ".self::button('Edit Washer 2'));
    $select = "#machine-{$b}-plug";
    expect($this->until($page, "document.querySelector('{$select}') !== null", 5))
        ->not->toBeNull('no plug picker: '.$page->script('document.querySelector("main").innerText'));
    expect($page->script("[...document.querySelector('{$select}').options].find(o => o.value === '{$s->device}').textContent"))
        ->toContain('on Washer 1');
    $page->select($select, (string) $s->device);

    $page->click("#machine-{$b} >> ".self::button('Move the plug here'));
    expect($this->until($page, "document.querySelector('[role=alertdialog]')?.textContent.includes('It is on Washer 1 now.') === true", 5))
        ->not->toBeNull('no move confirm');
    $page->click('[role=alertdialog] >> '.self::button('Move the plug'));

    $holder = fn () => $this->scalar('SELECT COALESCE((SELECT machine_id FROM machine_devices WHERE device_id = ? AND to_ms IS NULL), 0)', [$s->device]);
    $start = microtime(true);
    while ($holder() !== $b && microtime(true) - $start < 5) {
        $page->wait(0.1);
    }
    expect($holder())->toBe($b)
        ->and($this->until($page, "document.querySelector('[role=alertdialog]') === null", 5))->not->toBeNull('confirm stayed open');
});
