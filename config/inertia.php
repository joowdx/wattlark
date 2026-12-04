<?php

// Owner screens (research R18, R19): no server-side rendering, no Node at runtime, no history
// encryption (no APP_KEY, R10) and no devtools inside the shipped binary.

return [

    'ssr' => [
        'enabled' => false,
        'ensure_bundle_exists' => false,
    ],

    'pages' => [
        'ensure_pages_exist' => false,
        'paths' => [
            resource_path('js/pages'),
        ],
        'extensions' => ['tsx'],
    ],

    'testing' => [
        'ensure_pages_exist' => true,
    ],

    'expose_shared_prop_keys' => true,

    'store_previous_url' => false,

    'history' => [
        'encrypt' => false,
    ],

    'devtools' => [
        'enabled' => false,
        'except' => [],
        'storage' => [
            'path' => storage_path('inertia-devtools'),
            'ttl' => 24,
            'prune_interval' => 300,
            'limit' => 100,
        ],
        'middleware' => ['web'],
        'gate' => null,
        'redact' => [
            'keys' => ['password', 'password_confirmation', 'current_password'],
            'headers' => ['cookie', 'set-cookie'],
        ],
    ],

    'preserve_big_integers' => false,

];
