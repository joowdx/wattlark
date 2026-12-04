<?php

use Tests\Support\ApiHelpers;
use Tests\Support\BrowserHelpers;
use Tests\Support\RecorderHarness;
use Tests\Support\WebHelpers;
use Tests\TestCase;

pest()->extend(TestCase::class)->use(ApiHelpers::class)->use(RecorderHarness::class)->use(WebHelpers::class)->in('Feature');
pest()->extend(TestCase::class)->use(ApiHelpers::class)->use(RecorderHarness::class)->use(WebHelpers::class)->use(BrowserHelpers::class)->beforeEach(fn () => $this->shortFeed())->in('Browser');
pest()->extend(TestCase::class)->in('Unit');
