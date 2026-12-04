<?php

declare(strict_types=1);

namespace App\Drivers\Tapo;

/** What the SPAKE2+ prover sends and keeps (tpap_spake2p.rs `Proof`). */
final readonly class TpapProof
{
    public function __construct(
        /** X, uncompressed: the user_share. */
        public string $share,
        /** HMAC(prover confirm key, Y): the user_confirm. */
        public string $confirm,
        public string $sharedKey,
        public string $verifierConfirmKey,
        public string $proverConfirmKey,
        public string $z,
        public string $v,
        public string $mainKey,
    ) {}

    /** Whether the device's dev_confirm is HMAC(verifier confirm key, X). */
    public function verify(string $deviceConfirm): bool
    {
        return hash_equals(hash_hmac('sha256', $this->share, $this->verifierConfirmKey, true), $deviceConfirm);
    }
}
