<?php

declare(strict_types=1);

use App\Console\Commands\Serve\WebChild;
use App\Console\Commands\Serve\WebLauncher;
use App\Secrets\DecryptError;
use App\Secrets\KeyError;
use App\Secrets\MasterKey;
use App\Secrets\OwnerPassword;
use App\Secrets\Sealer;
use App\Secrets\Secret;
use Illuminate\Support\Facades\Artisan;

// T014: port of crates/wattlark-server/tests/secrets.rs plus the Rust-generated crypto vectors
// (research.md R8, compat.md sections 3 and 4).

function cryptoVectors(): stdClass
{
    return json_decode((string) file_get_contents(__DIR__.'/../Fixtures/crypto_vectors.json'), false, 512, JSON_THROW_ON_ERROR);
}

function keyDir(string $dataDir): string
{
    $dir = $dataDir.'/keys-'.bin2hex(random_bytes(4));
    mkdir($dir, 0700, true);

    return $dir;
}

test('key_file_is_created_owner_only', function () {
    $path = keyDir($this->dataDir).'/sub/master.key';
    [, $created] = MasterKey::loadOrCreate($path);
    expect($created)->toBeTrue();
    clearstatcache();
    expect(fileperms($path) & 0o777)->toBe(0o600)
        ->and(filesize($path))->toBe(32);
    [, $created] = MasterKey::loadOrCreate($path);
    expect($created)->toBeFalse('existing key must be reused');
});

test('refuses_a_key_readable_by_others', function () {
    $path = keyDir($this->dataDir).'/master.key';
    MasterKey::loadOrCreate($path);
    chmod($path, 0o644);
    expect(fn () => MasterKey::loadOrCreate($path))
        ->toThrow(fn (KeyError $e) => expect($e->kind)->toBe(KeyError::PERMISSIONS));
});

test('server_refuses_to_start_with_a_loose_key', function () {
    $path = (string) config('wattlark.key');
    MasterKey::loadOrCreate($path);
    chmod($path, 0o640);
    $this->app->instance(WebLauncher::class, new class implements WebLauncher
    {
        public function start(array $listen): WebChild
        {
            throw new LogicException('the web child must not start');
        }
    });

    expect(Artisan::call('wattlark:serve'))->toBe(1)
        ->and(Artisan::output())->toContain($path)->toContain('0600');
});

test('round_trip_and_tamper_checks', function () {
    $k = new Sealer(MasterKey::fromBytes(str_repeat("\x07", 32)));
    $pw = new Secret('plug-password-123');
    $sealed = $k->encrypt(5, $pw);
    expect(strlen($sealed->nonce))->toBe(24)
        ->and($sealed->ciphertext)->not->toContain('plug-', 'plaintext visible')
        ->and($k->decrypt(5, $sealed->ciphertext, $sealed->nonce)->expose())->toBe('plug-password-123');
    // another account id (AAD) fails
    expect(fn () => $k->decrypt(6, $sealed->ciphertext, $sealed->nonce))->toThrow(DecryptError::class);
    // a different key fails cleanly
    $other = new Sealer(MasterKey::fromBytes(str_repeat("\x08", 32)));
    expect(fn () => $other->decrypt(5, $sealed->ciphertext, $sealed->nonce))->toThrow(DecryptError::class);
    // a bad nonce fails cleanly
    expect(fn () => $k->decrypt(5, $sealed->ciphertext, str_repeat("\0", 3)))->toThrow(DecryptError::class);
    // fresh nonce each time
    expect($k->encrypt(5, $pw)->nonce)->not->toBe($sealed->nonce);
});

test('refuses a key file of the wrong length', function () {
    $path = keyDir($this->dataDir).'/master.key';
    file_put_contents($path, str_repeat('k', 31));
    chmod($path, 0o600);
    expect(fn () => MasterKey::loadOrCreate($path))
        ->toThrow(fn (KeyError $e) => expect($e->kind)->toBe(KeyError::LENGTH));
});

test('the bench key loads', function () {
    $path = keyDir($this->dataDir).'/bench.key';
    copy(__DIR__.'/../Fixtures/bench.key', $path);
    chmod($path, 0o600);
    [$key, $created] = MasterKey::loadOrCreate($path);
    expect($created)->toBeFalse()->and($key)->toBeInstanceOf(MasterKey::class);
});

test('sealed vector decrypts with the known key and account id AAD', function (stdClass $v) {
    $sealer = new Sealer(MasterKey::fromBytes(hex2bin(cryptoVectors()->master_key)));
    $ct = hex2bin($v->ciphertext);
    $nonce = hex2bin($v->nonce);
    expect($v->account_id)->toBeInt()
        ->and($sealer->decrypt($v->account_id, $ct, $nonce)->expose())->toBe($v->password)
        ->and(fn () => $sealer->decrypt($v->account_id + 1, $ct, $nonce))->toThrow(DecryptError::class);

    $resealed = $sealer->encrypt($v->account_id, new Secret($v->password));
    expect(strlen($resealed->ciphertext))->toBe(strlen($v->password) + 16)
        ->and($sealer->decrypt($v->account_id, $resealed->ciphertext, $resealed->nonce)->expose())->toBe($v->password);
})->with(function () {
    foreach (cryptoVectors()->sealed as $v) {
        yield "account {$v->account_id}" => [$v];
    }
});

test('argon2id vector verifies with the right password only', function (stdClass $v) {
    expect(OwnerPassword::verify($v->phc, new Secret($v->password)))->toBeTrue()
        ->and(OwnerPassword::verify($v->phc, new Secret($v->password.'x')))->toBeFalse();
})->with(function () {
    foreach (cryptoVectors()->argon2id as $i => $v) {
        yield "#{$i}" => [$v];
    }
});

test('a PHP-made owner hash uses the Rust parameters and verifies', function () {
    $hash = OwnerPassword::hash(new Secret('test-owner-password-1'));
    expect($hash)->toStartWith('$argon2id$v=19$m=19456,t=2,p=1$')
        ->and(OwnerPassword::verify($hash, new Secret('test-owner-password-1')))->toBeTrue()
        ->and(OwnerPassword::verify($hash, new Secret('test-owner-password-2')))->toBeFalse()
        ->and(OwnerPassword::verify('not a phc string', new Secret('x')))->toBeFalse()
        ->and(OwnerPassword::verify(password_hash('x', PASSWORD_BCRYPT), new Secret('x')))->toBeFalse();
});

test('an unknown login still costs one hash', function () {
    $t = hrtime(true);
    OwnerPassword::verify(cryptoVectors()->argon2id[0]->phc, new Secret('wrong'));
    $known = hrtime(true) - $t;
    $t = hrtime(true);
    expect(OwnerPassword::dummyVerify(new Secret('wrong')))->toBeFalse();
    $unknown = hrtime(true) - $t;
    expect($unknown)->toBeGreaterThan(intdiv($known, 4));
});

test('a Secret never shows its value', function () {
    $s = new Secret('hunter2hunter2');
    ob_start();
    var_dump($s);
    $dump = ob_get_clean();
    expect($dump)->not->toContain('hunter2')
        ->and(print_r($s, true))->not->toContain('hunter2')
        ->and(var_export($s, true))->not->toContain('hunter2')
        ->and(print_r((array) $s, true))->not->toContain('hunter2')
        ->and((string) $s)->not->toContain('hunter2')
        ->and(json_encode(['p' => $s]))->not->toContain('hunter2')
        ->and(fn () => serialize($s))->toThrow(LogicException::class)
        ->and((clone $s)->expose())->toBe('hunter2hunter2')
        ->and($s->expose())->toBe('hunter2hunter2');
});
