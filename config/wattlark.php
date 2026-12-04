<?php

// Server settings (contracts/compat.md §11). These three are the only environment the server
// reads; no secret is ever taken from the environment.
return [
    'version' => '0.2.0',

    // The data directory is dirname(db): it also holds wattlark.lock and storage/.
    'db' => env('WATTLARK_DB', 'data/wattlark.db'),

    // Used once an owner exists; until then the web server binds loopback only (R11).
    'bind' => env('WATTLARK_BIND', '0.0.0.0:8720'),

    // Path to the master key file, outside the store.
    'key' => env('WATTLARK_KEY', 'data/master.key'),

    // wattlark:serve (contracts/cli.md, research.md R2). Not read from the environment.
    'serve' => [
        // The web child: 'frankenphp' (the static binary: `run` with build/Caddyfile.tpl),
        // 'builtin' (`php -S`, development) or 'auto' (builtin when PHP_BINARY is a plain php).
        'launcher' => 'auto',
        'caddyfile' => base_path('build/Caddyfile.tpl'),
        // Planned exit (as on SIGTERM, exit 0) so the service manager starts a fresh process.
        'max_memory_mb' => 512,
        'max_uptime_s' => 7 * 86_400,
    ],
];
