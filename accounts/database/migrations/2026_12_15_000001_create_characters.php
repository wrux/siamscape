<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration {
    public function up(): void
    {
        Schema::create('characters', function (Blueprint $table) {
            $table->id();
            $table->string('owner_hash', 64);
            $table->string('name', 24);
            $table->string('name_key', 24);
            $table->unique(['owner_hash', 'name_key']);
            $table->text('progress')->nullable();
            $table->timestamps();
        });
        Schema::create('world_tickets', function (Blueprint $table) {
            $table->string('digest', 64)->primary();
            $table->foreignId('character_id')->constrained()->cascadeOnDelete();
            $table->integer('expires_at')->index();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('world_tickets');
        Schema::dropIfExists('characters');
    }
};
