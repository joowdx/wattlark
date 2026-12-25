//! Spec 015 M1 and M2: what real codes do. Real codes stay out of git; name a folder that holds
//! pictures of them. Prints no more of an account than its end.
//!
//! `WATTLARK_REAL_CODES=data/codes cargo test --test f015_real_codes -- --ignored --nocapture`

use std::path::PathBuf;

use app::support::Money;
use app::support::payment_qr::{PaymentCode, banks, picture};
use app::support::qr;

const ONE_PESO: Money = Money(100);

#[test]
#[ignore = "needs the owner's own codes"]
fn real_codes_are_read_and_take_an_amount() {
    let folder = PathBuf::from(std::env::var("WATTLARK_REAL_CODES").expect("name the folder"));
    let mut files: Vec<PathBuf> = std::fs::read_dir(&folder)
        .expect("open the folder")
        .map(|entry| entry.expect("read the folder").path())
        .filter(|path| {
            let kind = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            ["png", "jpg", "jpeg", "webp"].contains(&kind.to_lowercase().as_str())
        })
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no pictures in the folder");

    let mut refused = 0;
    for file in files {
        let name = file.file_name().unwrap_or_default().display().to_string();
        let bytes = std::fs::read(&file).expect("read a picture");
        let code = match picture::read(&bytes).and_then(|text| PaymentCode::read(&text)) {
            Ok(code) => code,
            Err(reason) => {
                println!("{name}: refused, {reason:?}");
                refused += 1;
                continue;
            }
        };
        let amount = code.with_amount(ONE_PESO);
        println!(
            "{name}: {} ({}), {:?}, ends in {}, account name {}, takes an amount {}",
            banks::suggested_name(code.bank_id()).unwrap_or("not a known bank"),
            code.bank_id(),
            code.kind(),
            code.account_end(),
            if code.account_name().is_some() {
                "yes"
            } else {
                "no"
            },
            if amount.is_some() { "yes" } else { "no" },
        );
        let text = amount.unwrap_or_else(|| code.content().to_owned());
        std::fs::write(file.with_extension("one-peso.svg"), qr::svg(&text))
            .expect("write the drawing");
    }
    assert_eq!(refused, 0, "codes were refused");
}
