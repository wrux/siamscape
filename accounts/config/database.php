<?php

return [
    'default' => 'sqlite',
    'connections' => [
        'sqlite' => [
            'driver' => 'sqlite',
            'database' => env('SIAMSCAPE_ACCOUNTS_DB', dirname(__DIR__, 2).'/data/world.sqlite'),
            'foreign_key_constraints' => true,
            'busy_timeout' => 2500,
            'journal_mode' => 'WAL',
            'transaction_mode' => 'IMMEDIATE',
        ],
    ],
];
