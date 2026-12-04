<?php

declare(strict_types=1);

namespace App\Domain;

use JsonSerializable;
use Stringable;

/** A MAC address, normalised to `AA:BB:CC:DD:EE:FF` (data-model.md devices.mac). */
final readonly class Mac implements JsonSerializable, Stringable
{
    /** Unicode White_Space, which Rust's `str::trim` strips. */
    private const string WHITE_SPACE = '\x{9}-\x{D}\x{20}\x{85}\x{A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}';

    /** @param list<int> $bytes six octets */
    private function __construct(private array $bytes) {}

    /**
     * Accepts `aa:bb:cc:dd:ee:ff`, `AA-BB-CC-DD-EE-FF` and `aabbccddeeff`, any case.
     *
     * @throws MacError
     */
    public static function parse(string $s): self
    {
        $t = preg_replace('/^['.self::WHITE_SPACE.']+|['.self::WHITE_SPACE.']+$/u', '', $s);
        if ($t === null) {
            throw new MacError($s); // not UTF-8, so never a Rust &str
        }
        if (strlen($t) === 12) {
            $hex = $t;
        } elseif (strlen($t) === 17) {
            $sep = $t[2];
            if ($sep !== ':' && $sep !== '-') {
                throw new MacError($s);
            }
            $hex = '';
            foreach (explode($sep, $t) as $i => $part) {
                if ($i > 5 || strlen($part) !== 2) {
                    throw new MacError($s);
                }
                $hex .= $part;
            }
        } else {
            throw new MacError($s);
        }
        $bytes = [];
        for ($i = 0; $i < 6; $i++) {
            $pair = substr($hex, $i * 2, 2);
            if (strlen($pair) !== 2 || ! ctype_xdigit($pair)) {
                throw new MacError($s);
            }
            $bytes[] = (int) hexdec($pair);
        }

        return new self($bytes);
    }

    /**
     * The serde `Deserialize` side: a JSON-decoded value must be a string in any accepted form.
     *
     * @throws MacError
     */
    public static function fromJson(mixed $value): self
    {
        if (! is_string($value)) {
            throw new MacError(get_debug_type($value));
        }

        return self::parse($value);
    }

    /** @return list<int> */
    public function bytes(): array
    {
        return $this->bytes;
    }

    public function equals(self $other): bool
    {
        return $this->bytes === $other->bytes;
    }

    public function __toString(): string
    {
        return vsprintf('%02X:%02X:%02X:%02X:%02X:%02X', $this->bytes);
    }

    public function jsonSerialize(): string
    {
        return (string) $this;
    }
}
