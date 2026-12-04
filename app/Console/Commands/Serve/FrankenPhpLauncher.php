<?php

declare(strict_types=1);

namespace App\Console\Commands\Serve;

use RuntimeException;

/**
 * Production web child (research.md R2): the FrankenPHP binary itself (PHP_BINARY inside
 * `wattlark php-cli`) serving the app in classic mode, from a Caddyfile rendered from
 * build/Caddyfile.tpl. `php-server` takes no thread settings, so the child is `run --config`,
 * which is what `php-server` runs underneath.
 */
final readonly class FrankenPhpLauncher implements WebLauncher
{
    public function __construct(
        private string $binary,
        private string $template,
        private string $configPath,
        private string $root,
    ) {}

    public function start(array $listen): WebChild
    {
        $tpl = @file_get_contents($this->template);
        if ($tpl === false) {
            throw new RuntimeException("cannot read the web server template {$this->template}");
        }
        $old = umask(0o077);
        try {
            if (@file_put_contents($this->configPath, self::render($tpl, $listen, $this->root)) === false) {
                throw new RuntimeException("cannot write {$this->configPath}");
            }
        } finally {
            umask($old);
        }

        return ProcessWebChild::spawn(
            [[$this->binary, 'run', '--config', $this->configPath, '--adapter', 'caddyfile']],
            dirname($this->root),
        );
    }

    /**
     * Fills `{{port}}`, `{{bind}}` (the listen hosts, space separated) and `{{root}}`.
     *
     * @param  non-empty-list<BindAddress>  $listen
     */
    public static function render(string $template, array $listen, string $root): string
    {
        return strtr($template, [
            '{{port}}' => (string) $listen[0]->port,
            '{{bind}}' => implode(' ', array_map(fn (BindAddress $a) => $a->host(), $listen)),
            '{{root}}' => $root,
        ]);
    }
}
