<?php

declare(strict_types=1);

use App\Http\Controllers\Web\HomeController;
use App\Http\Controllers\Web\LoginController;
use App\Http\Controllers\Web\SetupController;
use App\Http\Controllers\Web\ShopsController;
use App\Http\Middleware\AuditOk;
use App\Http\Middleware\LoopbackUntilOwner;
use Illuminate\Support\Facades\Route;

// The owner screens (contracts/ui-pages.md). Every route here is in the `web` group: the flash
// session, the CSRF rule and the shared props.

Route::get('/setup', [SetupController::class, 'show'])->name('setup');
Route::post('/setup', [SetupController::class, 'store'])->middleware([LoopbackUntilOwner::class, AuditOk::class]);
Route::get('/login', [LoginController::class, 'show'])->name('login');
Route::post('/login', [LoginController::class, 'store']);

Route::middleware('owner:web')->group(function (): void {
    Route::get('/', HomeController::class)->name('home');
    Route::post('/logout', [LoginController::class, 'destroy'])->name('logout');
    Route::get('/shops/new', [ShopsController::class, 'create'])->name('shops.create');

    Route::middleware(AuditOk::class)->group(function (): void {
        Route::post('/shops', [ShopsController::class, 'store'])->name('shops.store');
    });
});
