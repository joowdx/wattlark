<?php

declare(strict_types=1);

namespace App\Drivers;

enum DriverErrorKind: string
{
    /** The device rejected the credentials. */
    case Auth = 'auth';
    /** No answer at the network level (connection refused, no route, reset). */
    case Unreachable = 'unreachable';
    case Timeout = 'timeout';
    /** The device answered but the exchange failed. */
    case Protocol = 'protocol';
}
