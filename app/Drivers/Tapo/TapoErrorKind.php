<?php

declare(strict_types=1);

namespace App\Drivers\Tapo;

/** The variants of `tapo::Error` and `TapoResponseError` that the KLAP and TPAP paths can produce. */
enum TapoErrorKind
{
    /** TapoResponseError::Unauthorized; subKind is its kind (LOGIN, HASH_MISMATCH, …). */
    case Unauthorized;
    /** TapoResponseError::DeviceError; code is the device error_code. */
    case DeviceError;
    case EmptyResult;
    /** TapoResponseError::HttpError: a status the protocol does not expect. */
    case HttpError;
    case ResponseError;
    /** A result that does not deserialize (serde). */
    case Serde;
    /** reqwest errors, split as is_timeout / is_connect / is_request / body. */
    case HttpTimeout;
    case HttpConnect;
    case HttpRequest;
    case HttpBody;
    /** reqwest's json(): a body that is not the expected JSON. */
    case HttpDecode;
    /** Error::UnsupportedProtocol: a TPAP variant that is not ported. */
    case UnsupportedProtocol;
    /** anyhow errors (decryption, address syntax, …). */
    case Other;
}
