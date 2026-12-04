<?php

declare(strict_types=1);

namespace App\Recorder;

use RuntimeException;

/** The writer has stopped, or the write was dropped (Rust `writer::WriterGone`). */
final class WriterGone extends RuntimeException
{
    public function __construct()
    {
        parent::__construct('the writer has stopped');
    }
}
