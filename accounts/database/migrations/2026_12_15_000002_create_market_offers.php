<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration {
    public function up(): void
    {
        Schema::create('market_offers', function (Blueprint $table) {
            $table->id();
            $table->foreignId('seller_id')->constrained('characters')->restrictOnDelete();
            $table->string('item');
            $table->integer('quantity');
            $table->integer('price');
            $table->boolean('sold')->default(false);
            $table->index(['seller_id', 'sold']);
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('market_offers');
    }
};
