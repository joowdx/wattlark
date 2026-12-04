<?php

declare(strict_types=1);

namespace App\Domain;

/**
 * `events.cause` for gaps, in the diagnosis order of research.md R6 (after `server_stopped`).
 * `cases()` is Rust's `ALL` (order matters), `tryFrom()` its `parse`, `->value` its `as_str`.
 */
enum GapCause: string
{
    case ServerStopped = 'server_stopped';
    case ServerOffline = 'server_offline';
    case RouterUnreachable = 'router_unreachable';
    case PlugUnreachable = 'plug_unreachable';
    case PlugError = 'plug_error';
    case AuthFailed = 'auth_failed';
    case PlugRestarted = 'plug_restarted';
}
