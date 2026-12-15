<?php

use App\WorldTickets;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\DB;

Artisan::command('game:ticket {name}', function () {
    $name = trim($this->argument('name'));
    if (!preg_match('/^[\p{L}\p{M}0-9 _-]{1,24}$/uD', $name)) {
        $this->error('Choose a name with 1 to 24 letters, numbers, spaces, underscores or hyphens.');
        return 1;
    }
    // Local native profiles have their own namespace, separate from all guest cookies.
    $this->line(WorldTickets::issue('local-native', $name)['ticket']);
});

Artisan::command('game:characters', function () {
    $this->table(['ID', 'Name', 'Created', 'Has progress'],
        DB::table('characters')->orderByDesc('id')->get(['id', 'name', 'created_at', 'progress'])
            ->map(fn ($row) => [$row->id, $row->name, $row->created_at, $row->progress === null ? 'no' : 'yes']));
});

Artisan::command('game:import {id} {legacyName} {--file=}', function () {
    $file = $this->option('file') ?: dirname(__DIR__, 2).'/target/browser-players.json';
    $states = json_decode(file_get_contents($file), false, 512, JSON_THROW_ON_ERROR);
    $state = $states->{$this->argument('legacyName')} ?? null;
    if (!isset($state->inventory, $state->skill_xp, $state->journal, $state->quests, $state->quest_steps, $state->flags)) {
        $this->error('No complete character found for that legacy name.');
        return 1;
    }
    $changed = DB::table('characters')->where('id', $this->argument('id'))->whereNull('progress')
        ->update(['progress' => json_encode($state, JSON_THROW_ON_ERROR), 'updated_at' => now()]);
    if (!$changed) {
        $this->error('Character missing or already has progress. No changes made.');
        return 1;
    }
    $this->info('Copied legacy progress. Reconnect to load it.');
});
