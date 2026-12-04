<?php

use Tests\Support\ApiHelpers;
use Tests\TestCase;

pest()->extend(TestCase::class)->use(ApiHelpers::class)->use(\Tests\Support\RecorderHarness::class)->use(\Tests\Support\WebHelpers::class)->in('Feature', 'Browser');
pest()->extend(TestCase::class)->in('Unit');
