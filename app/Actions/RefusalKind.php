<?php

declare(strict_types=1);

namespace App\Actions;

/** Why an action refused; the HTTP layer maps each kind to a status (App\Http\ApiError). */
enum RefusalKind
{
    /** Bad input: a field rule, or a body that does not parse (400). */
    case Invalid;
    case NotFound;
    /** The write conflicts with what is stored (409). */
    case Conflict;
    /** Understood but cannot be done: unsupported driver, refused password (422). */
    case Unprocessable;
    case RateLimited;
    case BadCredentials;
    case Unauthenticated;
    case NotLocal;
    case AuditBroken;
    /** A plug or the LAN failed (502). */
    case Upstream;
}
