<?php

use App\Access;
use App\TestCharacter;
use App\WorldTickets;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Route;

// Only the same-origin Node gateway supplies this header. Reject direct browser forms.
Route::post('/{action}', function (Request $request, string $action) {
    abort_unless($request->isJson() && $request->header('X-Siam-Gateway') === '1' && !$request->headers->has('origin'), 403);
    $account = Access::account($request);
    $demo = $account && str_starts_with($account->owner_hash, 'demo:');
    if ($action === 'demo') {
        abort_if($account, 409, 'Sign out before entering the test account.');
        return TestCharacter::login($request);
    }
    $guest = Access::digest($request, 'guest');
    if ($action === 'session') {
        $owner = $account?->owner_hash ?? $guest;
        $characters = $owner ? DB::table('characters')->where('owner_hash', $owner)
            ->orderByDesc('updated_at')->get(['name','updated_at','last_x','last_z']) : [];
        return response()->json([
            'username' => $account?->username, 'characters' => $characters,
            'test_available' => TestCharacter::enabled(), 'demo' => $demo,
            'test_saved' => !$account && TestCharacter::enabled() && TestCharacter::savedAccount($request) !== null,
        ])
            ->header('Cache-Control', 'no-store');
    }
    if ($action === 'logout') {
        DB::table('game_sessions')->where('digest', Access::digest($request))->delete();
        return Access::response($request, '', ['ok' => true]);
    }
    if ($action === 'ticket') {
        abort_unless($account, 401, 'Sign in to play.');
        $input = $request->validate([
            'name' => ['required','string','max:24','regex:/^[\p{L}\p{M}0-9 _-]+$/uD'],
            'username' => ['required','string'],
        ]);
        abort_unless($input['username'] === $account->username, 401, 'Account changed. Sign in again.');
        if ($demo) {
            abort_unless(TestCharacter::enabled() && $input['name'] === TestCharacter::NAME, 403);
        }
        return response()->json(WorldTickets::issue($account->owner_hash, $input['name'], $account->digest))
            ->header('Cache-Control', 'no-store');
    }

    Access::limit('gateway:'.$request->ip(), 90);
    $change = $action === 'password';
    if ($change) {
        abort_unless($account, 401, 'Sign in again.');
        $username = $account->username;
    } else {
        $username = strtolower($request->validate(['username' => ['required','string','regex:/^[a-zA-Z0-9_-]{3,24}$/D']])['username']);
    }
    Access::limit('account:'.$username, 15);
    $input = $request->validate([
        'password' => ['required','string','min:15','max:128'],
        'current_password' => [$change ? 'required' : 'nullable','string','max:128'],
        'recovery' => [$action === 'recover' ? 'required' : 'nullable','string','max:64'],
        'import' => ['sometimes','boolean'],
    ]);
    $user = DB::table('game_accounts')->where('username', $username)->first();
    $invalid = 'Check your account name and credentials.';
    if ($action === 'login' || $change) {
        $password = $change ? $input['current_password'] : $input['password'];
        if (!$user) {
            password_hash($password, PASSWORD_ARGON2ID);
            abort(401, $invalid);
        }
        abort_unless(password_verify($password, $user->password), 401, $invalid);
    }
    if ($action === 'recover') {
        abort_unless($user && hash_equals($user->recovery_hash, hash('sha256', $input['recovery'])), 401, $invalid);
    }
    $code = bin2hex(random_bytes(20));
    $fields = $action === 'login' ? [] : [
        'password' => password_hash($input['password'], PASSWORD_ARGON2ID),
        'recovery_hash' => hash('sha256', $code), 'updated_at' => now(),
    ];
    return DB::transaction(function () use ($action,$username,$request,$user,$fields,$code,$guest,$input,$invalid) {
        if ($action === 'register') {
            abort_if(DB::table('game_accounts')->where('username',$username)->exists(), 409, 'That account name is unavailable.');
            $owner = bin2hex(random_bytes(32));
            $id = DB::table('game_accounts')->insertGetId($fields + [
                'username' => $username, 'owner_hash' => $owner, 'created_at' => now(),
            ]);
            if ($guest && ($input['import'] ?? false)) {
                $characters = DB::table('characters')->where('owner_hash',$guest);
                DB::table('world_tickets')->whereIn('character_id',(clone $characters)->select('id'))->delete();
                $characters->update(['owner_hash' => $owner]);
            }
        } else {
            $id = $user->id;
            $row = DB::table('game_accounts')->where('id',$id)->where('password',$user->password);
            abort_unless($row->exists(), 401, $invalid);
            if ($fields) {
                $row->update($fields);
                DB::table('game_sessions')->where('account_id',$id)->delete();
            }
        }
        return Access::enter($request, $id, $fields ? $code : null);
    });
})->whereIn('action', ['session','ticket','demo','login','register','logout','password','recover']);
