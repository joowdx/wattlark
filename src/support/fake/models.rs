//! The models of the simulated meters: each way to sign in, with and without a switch, and one
//! to four channels.

use crate::services::meter_driver::{MeterKind, MeterModel, SignIn};

/// The model tests use unless they say another.
pub const FAKE_MODEL: &str = "P110M";
pub const FAKE_OWN_PASSWORD: &str = "SIM-W1";
pub const FAKE_TWO_CHANNELS: &str = "SIM-W2";
pub const FAKE_THREE_CHANNELS: &str = "SIM-C3";
pub const FAKE_NO_SIGN_IN: &str = "SIM-P0";
pub const FAKE_FOUR_CHANNELS: &str = "SIM-C4";

const fn model(
    name: &'static str,
    codes: &'static [&'static str],
    kind: MeterKind,
    sign_in: SignIn,
    switch: bool,
    channels: u8,
) -> MeterModel {
    MeterModel {
        name,
        codes,
        kind,
        sign_in,
        switch,
        channels,
        tried: channels < 3,
    }
}

pub(super) static MODELS: [MeterModel; 6] = {
    use MeterKind::{Clamp, Plug, Wired};
    use SignIn::{Account, Nothing, OwnPassword};
    [
        model(FAKE_MODEL, &[FAKE_MODEL], Plug, Account, true, 1),
        model("Wired 1", &[FAKE_OWN_PASSWORD], Wired, OwnPassword, true, 1),
        model("Wired 2", &[FAKE_TWO_CHANNELS], Wired, OwnPassword, true, 2),
        model(
            "Clamp 3",
            &[FAKE_THREE_CHANNELS],
            Clamp,
            OwnPassword,
            false,
            3,
        ),
        model("Plug 0", &[FAKE_NO_SIGN_IN], Plug, Nothing, false, 1),
        model("Clamp 4", &[FAKE_FOUR_CHANNELS], Clamp, Nothing, false, 4),
    ]
};
