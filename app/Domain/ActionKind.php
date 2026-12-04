<?php

declare(strict_types=1);

namespace App\Domain;

/** The variants of Rust's `witness::Action`. */
enum ActionKind
{
    /** Open a gap starting at the last good reading; the caller diagnoses its cause. */
    case OpenGap;
    /** Close the open gap. A detail refines its cause to `plug_restarted`. */
    case CloseGap;
    case RelayOff;
    case RelayOn;
    /** A restart seen without a gap: an instant `plug_restarted` event. */
    case Restarted;
}
