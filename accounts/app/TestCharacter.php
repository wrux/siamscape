<?php

namespace App;

use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;

final class TestCharacter
{
    public const NAME = 'Mali Test';

    public static function enabled(): bool
    {
        return env('SIAMSCAPE_TEST_ACCOUNT', false) === true;
    }

    public static function savedAccount(Request $request): ?object
    {
        $digest = Access::digest($request, 'demo');
        return $digest ? DB::table('game_accounts')
            ->where('owner_hash', 'demo:'.substr($digest, 0, 58))->first(['id', 'username']) : null;
    }

    public static function login(Request $request)
    {
        abort_unless(self::enabled(), 404);
        Access::limit('test-login', 60);
        return DB::transaction(function () use ($request) {
            $account = self::savedAccount($request);
            if (!$account) {
                $token = bin2hex(random_bytes(32));
                $owner = 'demo:'.substr(hash('sha256', $token), 0, 58);
                // The colon keeps these identities outside the password login namespace.
                $username = 'demo:'.bin2hex(random_bytes(9));
                $id = DB::table('game_accounts')->insertGetId([
                    'username' => $username, 'owner_hash' => $owner,
                    'password' => '!', 'recovery_hash' => '!', 'created_at' => now(), 'updated_at' => now(),
                ]);
                $seed = file_get_contents(database_path('fixtures/test-character.json'));
                json_decode($seed, false, 512, JSON_THROW_ON_ERROR);
                DB::table('characters')->insert([
                    'owner_hash' => $owner, 'name' => self::NAME, 'name_key' => mb_strtolower(self::NAME),
                    'progress' => $seed, 'created_at' => now(), 'updated_at' => now(),
                ]);
            } else {
                $token = $request->cookie(Access::cookie('demo'));
                $id = $account->id;
                $username = $account->username;
            }
            return Access::enter($request, $id)
                ->setData(['name' => self::NAME, 'username' => $username])
                ->cookie(Access::cookie('demo'), $token, 60 * 24 * 365, '/api', null, $request->isSecure(), true, false, 'strict');
        });
    }
}
