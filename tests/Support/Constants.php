<?php

namespace Tests\Support;

/** Fixed values shared by the ported tests (crates/wattlark-server/tests/common). */
final class Constants
{
    public const OWNER_LOGIN = 'owner';

    public const OWNER_PASSWORD = 'test-owner-password-1';

    public const LOCAL_IP = '127.0.0.1';

    public const REMOTE_IP = '192.168.1.20';

    public const PLUG_MAC = 'AA:BB:CC:DD:EE:01';

    public const PLUG_IP = '192.168.1.50';

    public const TAPO_LOGIN = 'owner@example.com';

    /** A distinctive password so leak tests can search for it. */
    public const TAPO_PASSWORD = 'plug-Secret-7f3a9c';
}
