<?php

declare(strict_types=1);

use App\Http\Controllers\Web\AccountsController;
use App\Http\Controllers\Web\HomeController;
use App\Http\Controllers\Web\LoginController;
use App\Http\Controllers\Web\PlugsController;
use App\Http\Controllers\Web\SetupController;
use App\Http\Controllers\Web\ShopsController;
use App\Http\Controllers\Web\StatusController;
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
    Route::get('/shops/{shop}/status', StatusController::class)->name('status');
    Route::get('/shops/{shop}/plugs', [PlugsController::class, 'index'])->name('plugs');
    Route::get('/shops/{shop}/plugs/scan', [PlugsController::class, 'results'])->name('plugs.scan');
    // A scan only reads the plugs: no audit entry, so a broken history does not stop it.
    Route::post('/shops/{shop}/scan', [PlugsController::class, 'scan'])->name('plugs.scan.store');

    Route::middleware(AuditOk::class)->group(function (): void {
        Route::post('/shops', [ShopsController::class, 'store'])->name('shops.store');
        Route::post('/shops/{shop}/plugs', [PlugsController::class, 'store'])->name('plugs.store');
        Route::post('/plugs/{id}/enable', [PlugsController::class, 'enable'])->name('plugs.enable');
        Route::post('/plugs/{id}/disable', [PlugsController::class, 'disable'])->name('plugs.disable');
        Route::put('/accounts/{id}/password', [AccountsController::class, 'password'])->name('accounts.password');
        Route::post('/accounts/{id}/password', [AccountsController::class, 'passwordAlias']); // the 005 form
    });
});
