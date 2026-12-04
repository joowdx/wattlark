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
];
