<?php

namespace Tests\Support;

use Illuminate\Testing\TestResponse;

/**
 * Calls the JSON API as the signed-in owner, from the loopback address unless told otherwise
 * (port of `TestApp::call`, `call_from`, `setup`, `login`, `with_owner`).
 *
 * Recorder helpers (`settle`, `step`, `runSecs`, `registerPlug`) and the FakeClock / FakeLan
 * bindings are added with the classes they drive (T018, T026, T044+).
 */
trait ApiHelpers
{
    protected ?string $sessionCookie = null;

    protected function api(string $method, string $path, ?array $body = null, string $from = Constants::LOCAL_IP, array $headers = []): TestResponse
    {
        $server = ['REMOTE_ADDR' => $from, 'HTTP_ACCEPT' => 'application/json'];
        foreach ($headers as $k => $v) {
            $server['HTTP_'.strtoupper(str_replace('-', '_', $k))] = $v;
        }
        $cookies = $this->sessionCookie === null ? [] : ['wl_session' => $this->sessionCookie];
        $content = $body === null ? null : json_encode($body);
        if ($content !== null) {
            $server['CONTENT_TYPE'] = 'application/json';
        }

        return $this->call($method, $path, [], $cookies, [], $server, $content);
    }

    protected function setupOwner(string $login = Constants::OWNER_LOGIN, string $password = Constants::OWNER_PASSWORD): TestResponse
    {
        return $this->api('POST', '/api/setup', ['login' => $login, 'password' => $password]);
    }

    protected function login(string $login = Constants::OWNER_LOGIN, string $password = Constants::OWNER_PASSWORD): TestResponse
    {
        return $this->api('POST', '/api/login', ['login' => $login, 'password' => $password]);
    }

    /** A fresh server with the owner set up and signed in. */
    protected function withOwner(): static
    {
        $r = $this->setupOwner();
        $r->assertStatus(201);
        $this->sessionCookie = $r->getCookie('wl_session', false)?->getValue();

        return $this;
    }

    protected function scalar(string $sql, array $bindings = []): int
    {
        return (int) array_values((array) \DB::selectOne($sql, $bindings))[0];
    }

    protected function countRows(string $table): int
    {
        return $this->scalar("SELECT COUNT(*) FROM \"$table\"");
    }
}
