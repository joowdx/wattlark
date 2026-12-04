<?php

declare(strict_types=1);

namespace App\Console\Commands\Serve;

/**
 * Development web child: PHP's built-in server (`php -S`) through Laravel's router script, one
 * process per address, with a few workers so the live stream does not block other requests.
 * Not for production: the static binary uses {@see FrankenPhpLauncher}.
 */
final readonly class BuiltinServerLauncher implements WebLauncher
{
    public function __construct(
        private string $php,
        private string $publicPath,
        private string $router,
        private int $workers = 4,
    ) {}

    public function start(array $listen): WebChild
    {
        $env = getenv();
        $env['PHP_CLI_SERVER_WORKERS'] = (string) $this->workers;

        return ProcessWebChild::spawn(
            array_map(fn (BindAddress $a) => [$this->php, '-S', (string) $a, $this->router], $listen),
            $this->publicPath,
            $env,
            signalWorkers: true,
        );
    }
}
