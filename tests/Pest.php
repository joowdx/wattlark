<?php

use Tests\Support\ApiHelpers;
use Tests\TestCase;

pest()->extend(TestCase::class)->use(ApiHelpers::class)->in('Feature', 'Browser');
pest()->extend(TestCase::class)->in('Unit');
