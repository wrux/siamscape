<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration {
    public function up(): void
    {
        Schema::create('game_accounts', function (Blueprint $table) {
            $table->id();
            $table->string('username', 24)->unique();
            $table->string('owner_hash', 64)->unique();
            $table->string('password');
            $table->string('recovery_hash', 64);
            $table->timestamps();
        });
        Schema::create('game_sessions', function (Blueprint $table) {
            $table->string('digest', 64)->primary();
            $table->foreignId('account_id')->constrained('game_accounts')->cascadeOnDelete();
            $table->integer('expires_at')->index();
        });
        Schema::table('world_tickets', function (Blueprint $table) {
            $table->string('session_digest', 64)->nullable();
            $table->foreign('session_digest')->references('digest')->on('game_sessions')->cascadeOnDelete();
        });
        Schema::create('login_limits', function (Blueprint $table) {
            $table->string('bucket')->primary();
            $table->integer('attempts');
            $table->integer('expires_at')->index();
        });
    }

    public function down(): void
    {
        Schema::drop('login_limits');
        Schema::table('world_tickets', fn (Blueprint $table) => $table->dropConstrainedForeignId('session_digest'));
        Schema::drop('game_sessions');
        Schema::drop('game_accounts');
    }
};
