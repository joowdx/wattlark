<?php

declare(strict_types=1);

namespace App\Recorder;

use App\Recorder\NetDiag\Diagnosis;

/**
 * Why did a poll fail? Port of `netdiag.rs` (research.md R6). Bound in the container so tests
 * can inject a scripted fake.
 */
interface NetDiag
{
    /** Diagnoses a network-level poll failure for the plug at `$plugIp` (null: address unknown). */
    public function diagnose(?string $plugIp): Diagnosis;
}
