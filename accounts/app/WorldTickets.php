<?php

namespace App;

use Illuminate\Support\Facades\DB;

final class WorldTickets
{
    public static function issue(string $ownerHash, string $name, ?string $session = null): array
    {
        return DB::transaction(function () use ($ownerHash, $name, $session) {
            $key = ['owner_hash' => $ownerHash, 'name_key' => mb_strtolower($name)];
            $character = DB::table('characters')->where($key)->first(['id', 'name']);
            if (!$character) {
                $id = DB::table('characters')->insertGetId($key + [
                    'name' => $name, 'created_at' => now(), 'updated_at' => now(),
                ]);
            } else {
                $id = $character->id;
                $name = $character->name;
            }

            $ticket = bin2hex(random_bytes(32));
            DB::table('world_tickets')->where('expires_at', '<=', time())->delete();
            DB::table('world_tickets')->insert([
                'digest' => hash('sha256', $ticket),
                'character_id' => $id,
                'session_digest' => $session,
                'expires_at' => time() + 30,
            ]);

            return ['ticket' => $ticket, 'name' => $name, 'character_id' => $id];
        });
    }
}
