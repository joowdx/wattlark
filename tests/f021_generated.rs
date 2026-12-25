//! 021 over generated cases: a required photo or name is there or its reason is, photos taken
//! offline end up with their sale, and what steps make of an order with both parts, which the app's
//! tests read too.

mod f014_examples;
mod f021_common;

use std::time::{Duration, Instant};

use app::models::{MachineKind, ServicePhoto, ServicePhotoFile};
use app::services::order_replay::{Sold, replay};
use f014_examples::{agree, made, steps};
use f021_common::f018::f014::f010::PHONE_TOKEN;
use f021_common::f018::f014::f010::f003::{count, last_sale};
use f021_common::f018::f014::*;
use f021_common::photos::light_photo;
use f021_common::shoes::{Shoes, deliver, shoes};
use f021_common::with_photos;
use laravel::storage;
use laravel::testing::prelude::*;
use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::{RngExt, SeedableRng};
use serde_json::{Value, json};

fn one_of<T: Copy>(rng: &mut StdRng, some: &[T]) -> T {
    some[rng.random_range(0..some.len())]
}

/// A line that asked for anything and has anything, and whether that is enough.
fn any_line(f: &Shoes, rng: &mut StdRng, photo: &[u8]) -> (Value, bool) {
    let settings = ["no", "optional", "required"];
    let (asks, name) = (one_of(rng, &settings), one_of(rng, &settings));
    let (has, reason) = (rng.random_bool(0.5), rng.random_bool(0.3));
    let mut line = f.shoes(asks, name);
    if has {
        line = with_photos(line, &[(photo, 1_000)]);
    }
    if reason {
        line["no_photo"] = json!(one_of(rng, &["camera", "space"]));
    }
    let enough = match asks {
        "no" => !has && !reason,
        "optional" => !reason,
        _ => has != reason,
    };
    (line, enough)
}

#[laravel::test]
async fn f021_sc004_a_sale_has_what_is_required_or_says_why_not(app: Application) {
    let f = shoes(&app).await;
    let rng = &mut StdRng::seed_from_u64(21);
    let photo = light_photo(40, 30);
    let (mut taken, mut held) = (0, 0);
    for seq in 2..122 {
        let lines: Vec<(Value, bool)> = (0..rng.random_range(1..4))
            .map(|_| any_line(&f, rng, &photo))
            .collect();
        let name = rng.random_bool(0.6).then_some("Rica");
        let named = name.is_some() || lines.iter().all(|(l, _)| l["asks_name"] != "required");
        let enough = named && lines.iter().all(|(_, enough)| *enough);
        let lines: Vec<Value> = lines.into_iter().map(|(line, _)| line).collect();
        let answer = outcomes(&app, &[f.sale(seq, &lines, name)]).await;
        let want = if enough { "stored" } else { "cannot_store" };
        assert_eq!(answer, [want], "{name:?} {lines:#?}");
        *(if enough { &mut taken } else { &mut held }) += 1;
    }
    assert!(taken > 20 && held > 20, "{taken} taken, {held} held");
    assert_eq!(count("sales").await, taken);
}

#[laravel::test]
async fn f021_sc006_photos_taken_offline_are_all_with_their_sale(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let f = shoes(&app).await;
    let rng = &mut StdRng::seed_from_u64(6);
    let mut waiting = Vec::new();
    let mut sales = Vec::new();
    for seq in 2..12 {
        let mut lines = Vec::new();
        for no in 0..rng.random_range(1..4) {
            let files: Vec<Vec<u8>> = (0..rng.random_range(1..4))
                .map(|n| light_photo(20 + seq as u32, 20 + 10 * no + n))
                .collect();
            let photos: Vec<(&[u8], i64)> = files.iter().map(|p| (&p[..], 1_000)).collect();
            lines.push(with_photos(f.shoes("required", "no"), &photos));
            waiting.extend(files.into_iter().map(|file| (seq, file)));
        }
        sales.push(f.sale(seq, &lines, None));
    }
    let taken = waiting.len();
    assert_eq!(outcomes(&app, &sales).await, vec!["stored"; sales.len()]);

    let (mut cut, mut repeated) = (0, 0);
    while !waiting.is_empty() {
        waiting.shuffle(rng);
        let (seq, photo) = waiting.last().unwrap();
        match rng.random_range(0..4) {
            0 => {
                // The connection breaks in the middle of the file.
                let part = &photo[..rng.random_range(1..photo.len())];
                let answer = deliver(&app, PHONE_TOKEN, *seq, part).await;
                assert!(answer.status().is_client_error(), "{}", answer.status());
                cut += 1;
            }
            1 => {
                // It arrives, but the tablet never hears so, and sends it again.
                deliver(&app, PHONE_TOKEN, *seq, photo).await;
                repeated += 1;
            }
            2 => {
                let again = &sales[rng.random_range(0..sales.len())];
                outcomes(&app, std::slice::from_ref(again)).await;
            }
            _ => {
                let answer = deliver(&app, PHONE_TOKEN, *seq, photo).await;
                assert!(answer.status().is_success(), "{}", answer.status());
                waiting.pop();
            }
        }
    }
    assert!(
        cut > 5 && repeated > 5,
        "{cut} cut off, {repeated} repeated"
    );
    let photos = ServicePhoto::query().get().await.unwrap();
    assert_eq!(photos.len(), taken);
    for photo in photos {
        let file = ServicePhotoFile::find(photo.id).await.unwrap();
        assert!(file.is_some_and(|f| f.erased_ms.is_none()), "{photo:?}");
    }
}

#[laravel::test]
async fn f021_fr007_a_sale_with_twenty_photos_is_recorded_in_a_second(app: Application) {
    let f = shoes(&app).await;
    let files: Vec<Vec<u8>> = (0..20).map(|n| light_photo(20 + n, 20)).collect();
    let line = |files: &[Vec<u8>]| {
        let photos: Vec<(&[u8], i64)> = files.iter().map(|p| (&p[..], 1_000)).collect();
        with_photos(f.shoes("required", "no"), &photos)
    };
    let lines: Vec<Value> = files.chunks(5).map(line).collect();
    let sale = f.sale(2, &lines, None);
    let start = Instant::now();
    assert_eq!(outcomes(&app, &[sale]).await, ["stored"]);
    let took = start.elapsed();
    assert!(took < Duration::from_secs(1), "{took:?}");
    let kept = ServicePhoto::of_sales([last_sale().await.id])
        .await
        .unwrap();
    assert_eq!(kept.len(), 20);
}

/// The steps that anyone may have marked on an order, fitting or not.
fn any_steps(rng: &mut StdRng, sold: Sold) -> Value {
    let mut entries: Vec<Value> = Vec::new();
    let mut ts_ms = 0;
    for id in 1..=rng.random_range(3..13) {
        ts_ms += rng.random_range(0..4) * 10;
        let now = replay(sold, &steps(&json!(entries)));
        let kinds = [
            (MachineKind::Washer, sold.washes),
            (MachineKind::Dryer, sold.dries),
        ];
        let (kind, count) = one_of(rng, &kinds);
        let run = json!({ "kind": kind, "no": rng.random_range(1..=count) });
        let next: Vec<_> = [&now.laundry, &now.services]
            .into_iter()
            .filter_map(|part| part.as_ref()?.undoes_next)
            .collect();
        let step = one_of(
            rng,
            &[
                "put_in", "put_in", "put_in", "move", "take_out", "take_out", "take_out",
                "still_in", "not_done", "packed", "packed", "started", "started", "finished",
                "finished", "released", "undo", "undo",
            ],
        );
        let mut entry = json!({
            "id": id,
            "submission": format!("s{id:02}"),
            "position": 0,
            "step": step,
            "ts_ms": ts_ms,
            "arrived_ms": ts_ms + one_of(rng, &[0, 0, 0, 25]),
        });
        match step {
            "put_in" | "move" => {
                entry["run"] = run;
                entry["machine"] = json!(rng.random_range(1..4));
            }
            "take_out" | "still_in" => entry["run"] = run,
            "not_done" => {
                entry["run"] = run;
                entry["reason"] = json!("not wanted");
            }
            "released" => entry["reason"] = json!("in a hurry"),
            "undo" => {
                let last = next.last().map(|id| id.as_u128() as i64);
                let any = rng.random_range(1..=id);
                entry["undoes"] = json!(last.filter(|_| rng.random_bool(0.8)).unwrap_or(any));
                entry["reason"] = json!("wrong order");
            }
            _ => {}
        }
        entries.push(entry);
    }
    json!(entries)
}

/// 200 orders with laundry and a tracked service, as `fixtures/queue_orders.json` has its orders.
fn generated() -> String {
    let rng = &mut StdRng::seed_from_u64(2021);
    let orders = (1..=200).map(|n| {
        let sold = Sold {
            washes: rng.random_range(1..3),
            dries: rng.random_range(1..3),
            tracked: true,
            ms: 0,
        };
        let entries = any_steps(rng, sold);
        let mut order = made(&replay(sold, &steps(&entries)));
        order["what"] = json!(format!("generated {n}"));
        order["washes"] = json!(sold.washes);
        order["dries"] = json!(sold.dries);
        order["tracked"] = json!(true);
        order["sold_ms"] = json!(0);
        order["entries"] = entries;
        order.to_string()
    });
    let orders: Vec<String> = orders.collect();
    format!("{{\"orders\":[\n{}\n]}}\n", orders.join(",\n"))
}

#[test]
fn f021_as4_3_generated_orders_with_both_parts_are_as_the_app_reads_them() {
    let made = generated();
    if std::env::var_os("WRITE_EXAMPLES").is_some() {
        std::fs::write("tests/fixtures/queue_generated.json", &made).unwrap();
    }
    let kept = std::fs::read_to_string("tests/fixtures/queue_generated.json").unwrap();
    assert!(made == kept, "run this test with WRITE_EXAMPLES=1");
    assert_eq!(agree(&kept), 200);

    let orders: Value = serde_json::from_str(&kept).unwrap();
    let mut seen = std::collections::HashSet::new();
    for order in orders["orders"].as_array().unwrap() {
        let of = |part: &str| order[part]["stage"].as_str().unwrap().to_owned();
        let (laundry, services) = (of("laundry"), of("services"));
        let stage = order["stage"].as_str().unwrap();
        let both_ready = laundry == "ready" && services == "ready";
        assert_eq!(stage == "ready", both_ready, "{order}");
        assert_eq!(stage == "released", laundry == "released", "{order}");
        assert_eq!(laundry == "released", services == "released", "{order}");
        seen.insert((laundry, services));
    }
    assert!(seen.len() > 8, "{seen:?}");
}
