<?php

use App\Http\Controllers\Api\AccountsController;
use App\Http\Controllers\Api\AuthController;
use App\Http\Controllers\Api\DevicesController;
use App\Http\Controllers\Api\EventsController;
use App\Http\Controllers\Api\LiveController;
use App\Http\Controllers\Api\MachinesController;
use App\Http\Controllers\Api\ReadingsController;
use App\Http\Controllers\Api\ScanController;
use App\Http\Controllers\Api\ShopsController;
use App\Http\Controllers\Api\StatusController;
use App\Http\Controllers\Api\SystemController;
use App\Http\Middleware\AuditOk;
use App\Http\Middleware\LoopbackUntilOwner;
use App\Http\Middleware\OwnerSession;
use Illuminate\Support\Facades\Route;

// The JSON API under /api (contracts/http-api.md; Rust `api::router`). Middleware order gives
// Rust's refusal order: 403 not_local, 401 unauthenticated, 503 audit_broken, then the controller
// (404 for a bad path id, 400 for a bad body, then the action's own refusals).

Route::post('/setup', [AuthController::class, 'setup'])->middleware([LoopbackUntilOwner::class, AuditOk::class]);
Route::post('/login', [AuthController::class, 'login']);
Route::get('/health', [SystemController::class, 'health']);

Route::middleware(OwnerSession::class)->group(function (): void {
    Route::post('/logout', [AuthController::class, 'logout']);
    Route::get('/me', [AuthController::class, 'me']);

    Route::get('/shops', [ShopsController::class, 'index']);
    Route::get('/shops/{shop}/machines', [MachinesController::class, 'index']);
    Route::get('/shops/{shop}/accounts', [AccountsController::class, 'index']);
    Route::get('/shops/{shop}/devices', [DevicesController::class, 'index']);
    Route::post('/shops/{shop}/scan', ScanController::class);
    Route::get('/shops/{shop}/status', StatusController::class);
    Route::get('/shops/{shop}/live', LiveController::class);
    Route::get('/events', EventsController::class);
    Route::get('/readings', ReadingsController::class);
    Route::get('/audit', [SystemController::class, 'audit']);
    Route::get('/audit/verify', [SystemController::class, 'verify']);

    // Configuration writes: refused while the audit chain is broken.
    Route::middleware(AuditOk::class)->group(function (): void {
        Route::post('/shops', [ShopsController::class, 'store']);
        Route::patch('/shops/{id}', [ShopsController::class, 'update']);
        Route::post('/shops/{shop}/machines', [MachinesController::class, 'store']);
        Route::patch('/machines/{id}', [MachinesController::class, 'update']);
        Route::put('/machines/{id}/device', [MachinesController::class, 'device']);
        Route::post('/shops/{shop}/accounts', [AccountsController::class, 'store']);
        Route::put('/accounts/{id}/password', [AccountsController::class, 'password']);
        Route::post('/shops/{shop}/devices', [DevicesController::class, 'store']);
        Route::post('/devices/{id}/enable', [DevicesController::class, 'enable']);
        Route::post('/devices/{id}/disable', [DevicesController::class, 'disable']);
    });
});
