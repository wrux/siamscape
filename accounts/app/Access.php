<?php

namespace App;

use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;

final class Access
{
    private const LIFE = 604800;

    public static function cookie(string $kind = 'session'): string
    {
        return 'siam_'.$kind.'_'.substr(hash('sha256', config('database.connections.sqlite.database')), 0, 12);
    }

    public static function digest(Request $request, string $kind = 'session'): ?string
    {
        $value = $request->cookie(self::cookie($kind));
        return is_string($value) && preg_match('/^[a-f0-9]{64}$/D', $value) ? hash('sha256', $value) : null;
    }

    public static function account(Request $request): ?object
    {
        return DB::table('game_sessions as s')->join('game_accounts as a', 'a.id', '=', 's.account_id')
            ->where('s.digest', self::digest($request))->where('s.expires_at', '>', time())
            ->first(['a.*', 's.digest']);
    }

    public static function limit(string $key, int $max): void
    {
        $bucket = hash('sha256', $key);
        $hits = DB::transaction(function () use ($bucket) {
            DB::table('login_limits')->where('expires_at', '<=', time())->delete();
            DB::table('login_limits')->insertOrIgnore(['bucket' => $bucket, 'attempts' => 0, 'expires_at' => time()+300]);
            DB::table('login_limits')->where('bucket', $bucket)->increment('attempts');
            return DB::table('login_limits')->where('bucket', $bucket)->value('attempts');
        });
        abort_if($hits > $max, 429, 'Too many attempts. Try again in five minutes.');
    }

    public static function enter(Request $request, int $id, ?string $recovery = null)
    {
        $token = bin2hex(random_bytes(32));
        DB::table('game_sessions')->where('expires_at', '<=', time())->orWhere('digest', self::digest($request))->delete();
        DB::table('game_sessions')->insert([
            'account_id' => $id, 'digest' => hash('sha256', $token), 'expires_at' => time()+self::LIFE,
        ]);
        return self::response($request, $token, ['recovery' => $recovery]);
    }

    public static function response(Request $request, string $token, array $data)
    {
        return response()->json($data)->header('Cache-Control', 'no-store')
            ->cookie(self::cookie(), $token, $token === '' ? -1 : self::LIFE / 60,
                '/api', null, $request->isSecure(), true, false, 'strict');
    }
}
