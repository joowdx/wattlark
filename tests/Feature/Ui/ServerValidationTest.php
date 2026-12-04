<?php

declare(strict_types=1);

// The screens carry no browser-side checks (no `required`, lengths, patterns or email type): the
// server refuses every blank, short or overlong field, and the page shows it beside the field.

/** Sends a form from `$page` and returns the `errors` the page shows after the redirect back. */
function refusedOn(object $t, string $page, string $method, string $path, array $form): array
{
    $t->open($page);

    return $t->follow($t->web($method, $path, $form))['props']['errors'] ?? [];
}

test('setup_blank_short_and_long_fields_refused_by_the_server', function () {
    foreach ([
        'login' => [['', 'ab', str_repeat('a', 65)], 'password'],
        'password' => [['', 'short'], 'login'],
    ] as $field => [$values]) {
        foreach ($values as $v) {
            $form = ['login' => 'owner', 'password' => 'a-long-enough-pw', 'password_confirmation' => 'a-long-enough-pw', $field => $v];
            if ($field === 'password') {
                $form['password_confirmation'] = $v;
            }
            expect(refusedOn($this, '/setup', 'POST', '/setup', $form))->toHaveKey($field, message: "{$field} = '{$v}'");
        }
    }
    expect(refusedOn($this, '/setup', 'POST', '/setup', ['login' => 'owner', 'password' => 'a-long-enough-pw', 'password_confirmation' => 'another-long-pw']))
        ->not->toBeEmpty();
    expect($this->countRows('users'))->toBe(0);
});

test('blank_and_long_fields_refused_by_the_server', function () {
    $this->withOwner();
    $f = $this->registerPlug();
    $long = str_repeat('a', 101);

    foreach ([
        ['/shops/new', 'POST', '/shops', ['name' => '', 'time_zone' => 'Asia/Manila'], 'name'],
        ['/shops/new', 'POST', '/shops', ['name' => $long, 'time_zone' => 'Asia/Manila'], 'name'],
        ['/shops/new', 'POST', '/shops', ['name' => 'Other', 'time_zone' => ''], 'time_zone'],
        ["/shops/{$f->shop}/settings", 'PATCH', "/shops/{$f->shop}", ['name' => '', 'time_zone' => 'Asia/Manila', 'gap_threshold_s' => '10'], 'name'],
        ["/shops/{$f->shop}/settings", 'PATCH', "/shops/{$f->shop}", ['name' => 'Main', 'time_zone' => 'Asia/Manila', 'gap_threshold_s' => ''], 'gap_threshold_s'],
        ["/shops/{$f->shop}/machines", 'POST', "/shops/{$f->shop}/machines", ['name' => '', 'kind' => 'washer'], 'name'],
        ["/shops/{$f->shop}/machines", 'POST', "/shops/{$f->shop}/machines", ['name' => $long, 'kind' => 'washer'], 'name'],
        ["/shops/{$f->shop}/machines", 'PATCH', "/machines/{$f->machine}", ['name' => '', 'active' => '1'], 'name'],
        ["/shops/{$f->shop}/accounts", 'POST', "/shops/{$f->shop}/accounts", ['vendor' => 'tplink', 'login' => '', 'password' => 'pw'], 'login'],
        ["/shops/{$f->shop}/accounts", 'POST', "/shops/{$f->shop}/accounts", ['vendor' => 'tplink', 'login' => str_repeat('a', 255), 'password' => 'pw'], 'login'],
        ["/shops/{$f->shop}/accounts", 'POST', "/shops/{$f->shop}/accounts", ['vendor' => 'tplink', 'login' => 'other@example.com', 'password' => ''], 'password'],
        ["/shops/{$f->shop}/accounts", 'PUT', "/accounts/{$f->account}/password", ['password' => ''], 'password'],
        ["/shops/{$f->shop}/plugs", 'POST', "/shops/{$f->shop}/plugs", ['mac' => '', 'driver' => App\Drivers\Fake\FakeDriver::DRIVER, 'account_id' => (string) $f->account], 'mac'],
    ] as [$page, $method, $path, $form, $field]) {
        expect(refusedOn($this, $page, $method, $path, $form))->toHaveKey($field, message: "{$method} {$path} ".json_encode($form));
    }
});

test('blank_sign_in_refused_by_the_server', function () {
    $this->withOwner();
    $this->post('/logout');
    $errors = refusedOn($this, '/login', 'POST', '/login', ['login' => '', 'password' => '']);
    expect($errors)->not->toBeEmpty();
});
