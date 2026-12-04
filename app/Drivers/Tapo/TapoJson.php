<?php

declare(strict_types=1);

namespace App\Drivers\Tapo;

use JsonException;

/** The request and response JSON that KLAP and TPAP carry alike (TapoRequest, TapoResponse). */
final class TapoJson
{
    public static function request(string $method): string
    {
        return json_encode(['method' => $method, 'params' => null], JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES);
    }

    /**
     * The result object of a decrypted response, after validate_response().
     *
     * @return array<string, mixed>
     *
     * @throws TapoError
     */
    public static function result(string $plain): array
    {
        try {
            $response = json_decode($plain, true, 512, JSON_THROW_ON_ERROR);
        } catch (JsonException $e) {
            throw TapoError::serde($e->getMessage(), $e);
        }
        if (! is_array($response) || array_is_list($response)) {
            throw TapoError::serde('invalid type: expected struct TapoResponse');
        }
        if (! is_int($response['error_code'] ?? null)) {
            throw TapoError::serde('missing field `error_code`');
        }
        if ($response['error_code'] !== 0) {
            throw TapoError::fromErrorCode($response['error_code']);
        }
        $result = $response['result'] ?? null;
        if ($result === null) {
            throw TapoError::emptyResult();
        }
        if (! is_array($result) || ($result !== [] && array_is_list($result))) {
            throw TapoError::serde('invalid type: expected a result object');
        }

        return $result;
    }
}
