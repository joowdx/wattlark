<?php

declare(strict_types=1);

use App\Http\Controllers\Web\AccountsController;
use App\Http\Controllers\Web\EventsController;
use App\Http\Controllers\Web\HomeController;
use App\Http\Controllers\Web\LoginController;
use App\Http\Controllers\Web\MachinesController;
use App\Http\Controllers\Web\PlugsController;
use App\Http\Controllers\Web\SetupController;
use App\Http\Controllers\Web\ShopsController;
use App\Http\Controllers\Web\StatusController;
use App\Http\Controllers\Web\SystemController;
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
    Route::get('/shops/{shop}/events', EventsController::class)->name('events');
    Route::get('/shops/{shop}/settings', [ShopsController::class, 'settings'])->name('shops.settings');
    Route::get('/shops/{shop}/machines', [MachinesController::class, 'index'])->name('machines');
    Route::get('/shops/{shop}/accounts', [AccountsController::class, 'index'])->name('accounts');
    Route::get('/shops/{shop}/plugs', [PlugsController::class, 'index'])->name('plugs');
    Route::get('/shops/{shop}/plugs/scan', [PlugsController::class, 'results'])->name('plugs.scan');
    // A scan only reads the plugs: no audit entry, so a broken history does not stop it.
    Route::post('/shops/{shop}/scan', [PlugsController::class, 'scan'])->name('plugs.scan.store');
    Route::get('/system', [SystemController::class, 'show'])->name('system');
    // Checking the history writes nothing, and must work while it is broken.
    Route::post('/system/verify', [SystemController::class, 'verify'])->name('system.verify');

    Route::middleware(AuditOk::class)->group(function (): void {
        Route::post('/shops', [ShopsController::class, 'store'])->name('shops.store');
        Route::patch('/shops/{shop}', [ShopsController::class, 'update'])->name('shops.update');
        Route::post('/shops/{shop}/settings', [ShopsController::class, 'updateAlias']); // the 005 form
        Route::post('/shops/{shop}/machines', [MachinesController::class, 'store'])->name('machines.store');
        Route::patch('/machines/{id}', [MachinesController::class, 'update'])->name('machines.update');
        Route::post('/machines/{id}', [MachinesController::class, 'updateAlias']); // the 005 form
        Route::put('/machines/{id}/plug', [MachinesController::class, 'plug'])->name('machines.plug');
        Route::post('/machines/{id}/plug', [MachinesController::class, 'plugAlias']); // the 005 form
        Route::post('/shops/{shop}/accounts', [AccountsController::class, 'store'])->name('accounts.store');
        Route::post('/shops/{shop}/plugs', [PlugsController::class, 'store'])->name('plugs.store');
        Route::post('/plugs/{id}/enable', [PlugsController::class, 'enable'])->name('plugs.enable');
        Route::post('/plugs/{id}/disable', [PlugsController::class, 'disable'])->name('plugs.disable');
        Route::put('/accounts/{id}/password', [AccountsController::class, 'password'])->name('accounts.password');
        Route::post('/accounts/{id}/password', [AccountsController::class, 'passwordAlias']); // the 005 form
    });
});
