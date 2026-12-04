<?php

declare(strict_types=1);

namespace App\Store;

/** `store::shops::ShopInvalid`: which shop field failed its check. */
enum ShopInvalid: string
{
    case Name = 'name';
    case TimeZone = 'time_zone';
    case GapThreshold = 'gap_threshold_s';
}
