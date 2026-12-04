//! SPAKE2+ over P-256 with SHA-256, HKDF and HMAC (RFC 9383), the prover side TPAP logs in with.

use p256::elliptic_curve::group::Group;
use p256::elliptic_curve::sec1::ToSec1Point;
use p256::{ProjectivePoint, PublicKey, Scalar};

use super::crypto::{hkdf_sha256, hmac_sha256, pbkdf2_sha256, sha256};
use super::errors::response_error;
use crate::services::DriverError;

const M: [u8; 33] = hex33("02886e2f97ace46e55ba9dd7242579f2993b64e16ef3dcab95afd497333d8fa12f");
const N: [u8; 33] = hex33("03d8bbd6c639c62937b04d997f38c3770719c629d7014d49a24b4f98baa1292b49");

const fn hex33(text: &str) -> [u8; 33] {
    let t = text.as_bytes();
    let mut out = [0u8; 33];
    let mut i = 0;
    while i < 33 {
        out[i] = nibble(t[2 * i]) << 4 | nibble(t[2 * i + 1]);
        i += 1;
    }
    out
}

const fn nibble(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        _ => c - b'a' + 10,
    }
}

pub fn m() -> ProjectivePoint {
    decode(&M).expect("M is on the curve")
}

pub fn n() -> ProjectivePoint {
    decode(&N).expect("N is on the curve")
}

/// The uncompressed SEC1 bytes of `point`.
pub fn encode(point: &ProjectivePoint) -> Vec<u8> {
    point.to_affine().to_sec1_point(false).as_bytes().to_vec()
}

pub fn decode(bytes: &[u8]) -> Option<ProjectivePoint> {
    PublicKey::from_sec1_bytes(bytes)
        .ok()
        .map(|k| k.to_projective())
}

/// A big-endian number of any length, reduced mod the curve order.
pub fn reduce(bytes: &[u8]) -> Scalar {
    let base = Scalar::from(256u64);
    bytes.iter().fold(Scalar::ZERO, |acc, &b| {
        acc * base + Scalar::from(u64::from(b))
    })
}

pub fn scalar_bytes(scalar: &Scalar) -> [u8; 32] {
    use p256::elliptic_curve::ff::PrimeField;
    scalar.to_repr().into()
}

/// w0 and w1 from PBKDF2 of the credential, each half reduced mod n.
pub fn w0_w1(credential: &[u8], salt: &[u8], iterations: u32) -> (Scalar, Scalar) {
    let key = pbkdf2_sha256(credential, salt, iterations, 80);
    (reduce(&key[..40]), reduce(&key[40..]))
}

pub fn context(user_random: &[u8], dev_random: &[u8]) -> [u8; 32] {
    sha256(&[b"PAKE V1", user_random, dev_random])
}

/// Each item as its 8-byte little-endian length and then its bytes.
pub fn transcript(items: &[&[u8]]) -> Vec<u8> {
    items
        .iter()
        .flat_map(|item| [&(item.len() as u64).to_le_bytes()[..], item].concat())
        .collect()
}

pub struct Keys {
    pub main_key: [u8; 32],
    pub prover_confirm_key: [u8; 32],
    pub verifier_confirm_key: [u8; 32],
    pub shared_key: [u8; 32],
}

impl Keys {
    pub fn from_transcript(transcript: &[u8]) -> Self {
        let main_key = sha256(&[transcript]);
        let confirm = hkdf_sha256(&main_key, b"", b"ConfirmationKeys", 64);
        Self {
            main_key,
            prover_confirm_key: confirm[..32].try_into().unwrap(),
            verifier_confirm_key: confirm[32..].try_into().unwrap(),
            shared_key: hkdf_sha256(&main_key, b"", b"SharedKey", 32)
                .try_into()
                .unwrap(),
        }
    }
}

pub struct Proof {
    pub share: Vec<u8>,
    pub z: Vec<u8>,
    pub v: Vec<u8>,
    pub keys: Keys,
    /// What the prover sends to show it knows the password.
    pub confirm: [u8; 32],
    /// What the verifier must answer to show the same.
    pub expected_confirm: [u8; 32],
}

/// The prover's share and keys for the verifier's share `peer` (RFC 9383 section 3.3).
#[allow(clippy::too_many_arguments)]
pub fn prove(
    context: &[u8],
    prover_id: &[u8],
    verifier_id: &[u8],
    x: &Scalar,
    w0: &Scalar,
    w1: &Scalar,
    peer: &[u8],
) -> Result<Proof, DriverError> {
    let (m, n) = (m(), n());
    let share = encode(&(ProjectivePoint::GENERATOR * x + m * w0));
    let y = decode(peer).ok_or_else(|| {
        response_error("The device's share (`dev_share`) is not a point on the P-256 curve")
    })?;
    let unblinded = y - n * w0;
    let (z, v) = (unblinded * x, unblinded * w1);
    if bool::from(z.is_identity()) || bool::from(v.is_identity()) {
        return Err(response_error(
            "The device's share (`dev_share`) leads to a key that is not secret",
        ));
    }
    let (z, v) = (encode(&z), encode(&v));
    let keys = Keys::from_transcript(&transcript(&[
        context,
        prover_id,
        verifier_id,
        &encode(&m),
        &encode(&n),
        &share,
        peer,
        &z,
        &v,
        &scalar_bytes(w0),
    ]));
    Ok(Proof {
        confirm: hmac_sha256(&keys.prover_confirm_key, peer),
        expected_confirm: hmac_sha256(&keys.verifier_confirm_key, &share),
        share,
        z,
        v,
        keys,
    })
}
