<?php

use App\WorldTickets;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Route;

Route::post('/ticket', function (Request $request) {
    abort_unless($request->isJson(), 415);
    $input = $request->validate([
        'name' => ['required', 'string', 'max:24', 'regex:/^[\\p{L}\\p{M}0-9 _-]+$/u'],
    ]);
    $cookie = 'siam_guest_'.substr(hash('sha256', config('database.connections.sqlite.database')), 0, 12);
    $secret = $request->cookie($cookie);
    if (!is_string($secret) || !preg_match('/^[a-f0-9]{64}$/D', $secret)
        || !DB::table('characters')->where('owner_hash', hash('sha256', $secret))->exists()) {
        $secret = bin2hex(random_bytes(32));
    }

    return response()->json(WorldTickets::issue(hash('sha256', $secret), $input['name']))
        ->header('Cache-Control', 'no-store')
        ->cookie($cookie, $secret, 60 * 24 * 365, '/api', null, $request->isSecure(), true, false, 'strict');
});
