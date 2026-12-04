<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\DB;

// The Rust schema, byte for byte (research R9). Never alter these tables with the schema builder:
// Laravel's SQLite alter rebuilds the table and drops its triggers and CHECKs.
return new class extends Migration
{
    public function up(): void
    {
        DB::unprepared(file_get_contents(database_path('schema/0001_init.sql')));
    }
};
