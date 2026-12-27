//! 021 over generated cases: a required photo or name is there or its reason is, photos taken
//! offline end up with their sale, and what steps make of an order with both parts, which the app's
//! tests read too.

use crate::f014_examples;
use crate::f021_common;

use std::time::{Duration, Instant};

use app::actions::order_numbers;
use app::models::{MachineKind, Phone, PhoneRecord, RecordKind, ServicePhoto, ServicePhotoFile};
use app::services::order_replay::{Sold, replay};
use app::support::now_ms;
use f014_examples::{agree, made, steps};
use f021_common::f018::f014::f010::f003::{count, last_sale};
use f021_common::f018::f014::f010::{PHONE_TOKEN, api_get};
use f021_common::f018::f014::f013::{SECOND_TOKEN, outcomes_from, second_tablet, sign_in_on};
use f021_common::f018::f014::*;
use f021_common::f018::line;
use f021_common::photos::light_photo;
use f021_common::shoes::{Shoes, deliver, shoes};
use f021_common::{asking, fingerprint, with_photos, with_photos_of};
use laravel::storage;
use laravel::str::Uuid;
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
        let now = replay(sold, &[], &steps(&json!(entries)));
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
        let mut order = made(&replay(sold, &[], &steps(&entries)));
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

/// A step or a change of photos, as one of the two tablets made it.
struct Event {
    by_ben: bool,
    ms: i64,
    kind: &'static str,
    data: Value,
}

/// What the server should know of one order, worked out apart from its own code.
#[derive(Default)]
struct Known {
    /// The photos of each of the two single items.
    stand: [Vec<String>; 2],
    /// When the work started and when that start was undone.
    starts: Vec<(i64, Option<i64>)>,
    stored: Vec<Value>,
    refused: usize,
}

impl Known {
    fn started_at(&self, ms: i64) -> bool {
        let covers = |(from, to): &(i64, Option<i64>)| *from <= ms && to.is_none_or(|to| ms < to);
        self.starts.iter().any(covers)
    }

    /// Whether the rules let `event`, a change of a photo, in now; if so it is made.
    fn takes(&mut self, event: &Event) -> bool {
        let locked = self.started_at(event.ms);
        let photos = &mut self.stand[event.data["piece"].as_i64().unwrap() as usize - 1];
        let text = |of: &Value| of.as_str().map(str::to_owned);
        let adds = text(&event.data["adds"]["sha256"]);
        let place = text(&event.data["removes"]).map(|gone| photos.iter().position(|p| *p == gone));
        let fits = match (place, &adds) {
            (Some(None), _) => false,
            (Some(Some(_)), None) => photos.len() > 1,
            (Some(Some(_)), Some(_)) => true,
            (None, _) => photos.len() < 5,
        };
        if locked || !fits {
            self.refused += 1;
            return false;
        }
        match place.flatten() {
            Some(at) => drop(photos.splice(at..=at, adds)),
            None => photos.extend(adds),
        }
        photos.sort();
        true
    }

    fn step(&mut self, event: &Event) {
        let step = &event.data["steps"][0];
        if step["step"] == "started" {
            self.starts.push((event.ms, None));
        } else {
            let open = self.starts.iter_mut().filter(|(_, to)| to.is_none());
            open.min_by_key(|(from, _)| (event.ms - from).abs())
                .unwrap()
                .1 = Some(event.ms);
        }
    }
}

/// What two tablets that do not hear of each other do with order `n` in its minute.
fn any_events(
    rng: &mut StdRng,
    n: i64,
    at_ms: i64,
    order: Uuid,
    start: &[Vec<String>; 2],
) -> Vec<Event> {
    let mut events = Vec::new();
    // The one start or undo that comes next, and whose start it was.
    let mut started: Option<(bool, i64)> = None;
    // What each tablet thinks that stands: its own changes only.
    let mut seen = [start.clone(), start.clone()];
    for no in 1..=rng.random_range(4..10) {
        let by_ben = rng.random_bool(0.4);
        let seq = if by_ben { 5_000 } else { 2_000 } + n * 20 + no;
        let ms = at_ms + no * 3_000;
        let named = if by_ben {
            json!({ "id": order })
        } else {
            json!({ "key": key(n + 1) })
        };
        let (kind, mut data) = match rng.random_range(0..10) {
            0..=1 if started.is_none() => {
                started = Some((by_ben, seq));
                ("queue", json!({ "steps": [step("started")] }))
            }
            0..=3 if started.is_some_and(|(ben, _)| ben == by_ben) => {
                let undoes = json!({ "key": key(started.take().unwrap().1) });
                (
                    "queue",
                    json!({ "steps": [{ "step": "undo", "undoes": undoes }] }),
                )
            }
            _ => {
                let piece = rng.random_range(0..2);
                let photos = &mut seen[usize::from(by_ben)][piece];
                let gone = (rng.random_bool(0.6) && !photos.is_empty())
                    .then(|| photos.remove(rng.random_range(0..photos.len())));
                let new = gone.is_none() || rng.random_bool(0.6);
                let new = new.then(|| fingerprint(format!("{n} {no}").as_bytes()));
                photos.extend(new.clone());
                let mut data = json!({ "line": 1, "piece": piece + 1 });
                if let Some(gone) = gone {
                    data["removes"] = json!(gone);
                }
                if let Some(new) = new {
                    data["adds"] = json!({ "sha256": new, "before_ms": 500 });
                }
                ("photos", data)
            }
        };
        data["order"] = named;
        data["seq"] = json!(seq);
        events.push(Event {
            by_ben,
            ms,
            kind,
            data,
        });
    }
    events
}

/// 021 SC-011, SC-006: whatever two tablets do with an order and however late that arrives, the
/// photos are those that the rules leave, and none is lost. The app makes the same of the file.
#[laravel::test]
async fn f021_sc011_generated_changes_give_the_same_photos_as_the_app(app: Application) {
    let f = shoes(&app).await;
    second_tablet(&f.kit).await;
    let ben = sign_in_on(&app, SECOND_TOKEN, "ben").await;
    let rng = &mut StdRng::seed_from_u64(11);
    let (mut examples, mut refused, mut stored, mut marked, mut photos) = (Vec::new(), 0, 0, 0, 0);
    for n in 1..=30 {
        let at_ms = f.from + n * MINUTE;
        let mut known = Known::default();
        let mut sold_with = Vec::new();
        for (piece, stand) in known.stand.iter_mut().enumerate() {
            for no in 0..rng.random_range(1..=5) {
                let photo = format!("{n} {piece} {no}");
                stand.push(fingerprint(photo.as_bytes()));
                sold_with.push((piece as i64 + 1, photo));
            }
        }
        let mut cleaning = asking(line(&f.sells.shoes, 2, 25_000, &[]), "required", "no", true);
        for piece in 1..=2 {
            let of_piece = sold_with.iter().filter(|(of, _)| *of == piece);
            let of_piece: Vec<_> = of_piece.map(|(_, p)| (p.as_bytes(), 1_000)).collect();
            cleaning = with_photos_of(cleaning, piece, &of_piece);
        }
        let mut sale = f.sale(n + 1, &[cleaning], None);
        sale["data"]["order_number"] = json!(n);
        assert_eq!(outcomes(&app, &[sale.clone()]).await, ["stored"]);
        let first = known.stand.clone();
        known.stand.iter_mut().for_each(|photos| photos.sort());

        let order = order(n).await.order;
        let (bens, anas): (Vec<Event>, Vec<Event>) = any_events(rng, n, at_ms, order.id, &first)
            .into_iter()
            .partition(|event| event.by_ben);
        let mut waiting = [anas.into_iter().peekable(), bens.into_iter().peekable()];
        while waiting.iter_mut().any(|of| of.peek().is_some()) {
            let Some(mut event) = waiting[rng.random_range(0..2)].next() else {
                continue;
            };
            let seq = event.data.as_object_mut().unwrap().remove("seq").unwrap();
            let (by, token) = match event.by_ben {
                true => (&ben, SECOND_TOKEN),
                false => (&f.ana, PHONE_TOKEN),
            };
            let mut record = by.record(
                seq.as_i64().unwrap(),
                event.kind,
                event.ms,
                event.data.clone(),
            );
            record["time_certain"] = json!(!event.by_ben);
            let answer = outcomes_from(&app, token, &[record.clone()]).await;
            if event.kind == "queue" {
                assert_eq!(answer, ["stored"], "order {n}: {record}");
                known.step(&event);
            } else if known.takes(&event) {
                assert_eq!(answer, ["stored"], "order {n}: {record}");
                event.data["ms"] = json!(event.ms);
                known.stored.push(event.data);
            } else {
                assert_eq!(answer, ["cannot_store"], "order {n}: {record}");
            }
            if rng.random_bool(0.3) {
                // The answer was lost, so it is sent again.
                assert_eq!(outcomes_from(&app, token, &[record]).await, answer);
            }
        }

        let kept = ServicePhoto::of_sales([order.sale_id]).await.unwrap();
        let added = known
            .stored
            .iter()
            .filter(|c| c["adds"].is_object())
            .count();
        assert_eq!(
            kept.len(),
            sold_with.len() + added,
            "order {n} lost a photo"
        );
        let mut standing = ServicePhoto::standing_of([order.sale_id]).await.unwrap();
        standing.sort_by(|a, b| a.sha256.cmp(&b.sha256));
        let of_piece = |piece: i64| {
            let of_piece = standing.iter().filter(|p| p.piece == piece);
            of_piece.map(|p| p.sha256.clone()).collect::<Vec<_>>()
        };
        assert_eq!([of_piece(1), of_piece(2)], known.stand, "order {n}");

        let page = app.get(format!("/orders/{}", order.id));
        let page = page.acting_as(&f.kit.pos.owner).await.assert_inertia();
        for change in page.prop("sale.photo_changes").unwrap().as_array().unwrap() {
            let late = known.started_at(change["ts_ms"].as_i64().unwrap());
            assert_eq!(change["after_start"], late, "order {n}: {change}");
            marked += usize::from(late);
        }
        refused += known.refused;
        stored += known.stored.len();
        photos += kept.len();
        for change in &mut known.stored {
            let fields = change.as_object_mut().unwrap();
            fields.retain(|name, _| ["piece", "removes", "adds"].contains(&name.as_str()));
        }
        examples.push(json!({ "photos": first, "changes": known.stored, "stand": known.stand }));
    }
    assert!(
        stored > 30 && refused > 15 && marked > 3,
        "{stored} stored, {refused} wait, {marked} marked"
    );
    let waiting = PhoneRecord::query().filter(PhoneRecord::kind.eq(RecordKind::Photos));
    let waiting = waiting.filter(PhoneRecord::held_reason.is_not_null());
    assert_eq!(waiting.count().await.unwrap(), refused as u64);
    assert_eq!(count("service_photos").await, photos as i64);
    assert_history_agrees().await;

    let examples: Vec<String> = examples.iter().map(Value::to_string).collect();
    let made = format!("{{\"orders\":[\n{}\n]}}\n", examples.join(",\n"));
    let file = "tests/fixtures/photo_changes.json";
    if std::env::var_os("WRITE_EXAMPLES").is_some() {
        std::fs::write(file, &made).unwrap();
    }
    let kept = std::fs::read_to_string(file).unwrap_or_default();
    assert!(made == kept, "run this test with WRITE_EXAMPLES=1");
}

/// 50 orders of 4 items, and one sale of 20 items, all with 5 photos each.
#[laravel::test]
async fn f021_fr007_many_items_with_five_photos_are_quick(app: Application) {
    let f = shoes(&app).await;
    let cleaning = |n: i64, quantity: i64| {
        let of_shoes = line(&f.sells.shoes, quantity, 25_000, &[]);
        let mut cleaning = asking(of_shoes, "required", "no", true);
        for piece in 1..=quantity {
            let files: Vec<String> = (0..5).map(|no| format!("{n} {piece} {no}")).collect();
            let photos: Vec<_> = files.iter().map(|p| (p.as_bytes(), 1_000)).collect();
            cleaning = with_photos_of(cleaning, piece, &photos);
        }
        cleaning
    };
    let mut numbers = Vec::new();
    for n in 1..=50 {
        if numbers.is_empty() {
            let phone = Phone::by_token(PHONE_TOKEN).await.unwrap().unwrap();
            numbers = order_numbers::give(&phone, now_ms()).await.unwrap();
        }
        let items = if n == 1 { 20 } else { 4 };
        let mut sale = f.sale(2, &[cleaning(n, items)], None);
        sale["seq"] = json!(n + 1);
        sale["key"] = json!(key(n + 1));
        sale["data"]["order_number"] = json!(numbers.remove(0));
        let start = Instant::now();
        assert_eq!(outcomes(&app, &[sale]).await, ["stored"]);
        let took = start.elapsed();
        assert!(
            n > 1 || took < Duration::from_secs(1),
            "the sale took {took:?}"
        );
    }
    let start = Instant::now();
    let page = owner_page(&app, &f.kit, "queue?part=services").await;
    let took = start.elapsed();
    page.assert_inertia().has_count("orders", 50);
    assert!(took < Duration::from_secs(1), "the page took {took:?}");
    let start = Instant::now();
    let queue: Value = api_get(&app, "/queue", &f.ana.token).await.json();
    let took = start.elapsed();
    assert_eq!(queue["orders"].as_array().unwrap().len(), 50);
    assert!(
        took < Duration::from_secs(1),
        "the app's list took {took:?}"
    );
}
