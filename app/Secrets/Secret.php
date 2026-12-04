<?php

declare(strict_types=1);

namespace App\Secrets;

use JsonSerializable;
use LogicException;
use SensitiveParameter;
use stdClass;
use Stringable;
use WeakMap;

/**
 * A password held in memory (port of `wattlark_core::Secret`, FR-006, SC-005). The value lives
 * outside the object's properties, so var_dump, print_r, var_export, array casts, JSON and string
 * casts all show it redacted, and serialize() refuses. `expose()` is the only accessor: call
 * sites are easy to grep.
 */
final class Secret implements JsonSerializable, Stringable
{
    private const string REDACTED = '[redacted]';

    /** @var WeakMap<stdClass, string>|null */
    private static ?WeakMap $values = null;

    /** An empty key object: clones share it, so they share the value. */
    private readonly stdClass $handle;

    public function __construct(#[SensitiveParameter] string $value)
    {
        $this->handle = new stdClass;
        self::store()[$this->handle] = $value;
    }

    public function expose(): string
    {
        return self::store()[$this->handle];
    }

    /** @return array<string, string> */
    public function __debugInfo(): array
    {
        return ['value' => self::REDACTED];
    }

    public function __toString(): string
    {
        return self::REDACTED;
    }

    public function jsonSerialize(): string
    {
        return self::REDACTED;
    }

    public function __serialize(): array
    {
        throw new LogicException('a Secret cannot be serialized');
    }

    public function __unserialize(array $data): void
    {
        throw new LogicException('a Secret cannot be unserialized');
    }

    /** @return WeakMap<stdClass, string> */
    private static function store(): WeakMap
    {
        return self::$values ??= new WeakMap;
    }
}
