//! 014 research R16: every save that changes a shop's queue raises its number once, after the save.

use crate::f014_common;

use app::actions::{Made, Refusal, order_names, void_decisions, void_requests};
use app::http::resources::LiveEvent;
use app::models::Outcome;
use app::services::{LiveFeed, QueueNews};
use f014_common::*;
use laravel::db;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

/// How much the shop's number grew since the last ask.
struct Ear {
    news: Inject<QueueNews>,
    shop: Uuid,
    last: i64,
}

impl Ear {
    async fn on(f: &Floor<'_>) -> Self {
        let news = f.app.resolve::<QueueNews>().await;
        Self {
            last: news.revision(f.p.shop.id),
            shop: f.p.shop.id,
            news,
        }
    }

    fn heard(&mut self) -> i64 {
        let now = self.news.revision(self.shop);
        let grew = now - self.last;
        self.last = now;
        grew
    }
}

#[laravel::test]
async fn f014_sc006_every_kind_of_change_is_told_once(app: Application) {
    let f = floor(&app).await;
    let mut ear = Ear::on(&f).await;
    let elsewhere = ear.news.revision(f.p.other_shop.id);

    let order = f.sell(1, 1, Some("Ana")).await;
    assert_eq!(ear.heard(), 1, "a sale with its name");
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    assert_eq!(ear.heard(), 1, "a step");
    let two = [put_in(dry(1), &f.p.dryer), step("packed")];
    f.marked(&order, &two).await;
    assert_eq!(ear.heard(), 1, "two steps of one save");

    let (owner, made) = (&f.p.owner, Made::at(f.now()));
    let key = laravel::str::random(32);
    order_names::change(owner, &order, &key, None, None, &made)
        .await
        .unwrap();
    assert_eq!(ear.heard(), 1, "a name");

    let sale = f.sale(&order).await;
    void_requests::request(owner, &sale, "Wrong order", None, &made)
        .await
        .unwrap();
    assert_eq!(ear.heard(), 1, "a void approved at once");
    assert_eq!(ear.news.revision(f.p.other_shop.id), elsewhere);
}

#[laravel::test]
async fn f014_sc006_the_owners_answer_to_a_void_is_told(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    let sale = f.sale(&order).await;
    let request = laravel::model::create!(app::models::VoidRequest {
        shop_id: sale.shop_id,
        sale_id: sale.id,
        reason: "Wrong order".to_owned(),
        requested_by: f.p.ana.id,
        ts_ms: f.now(),
        arrived_ms: f.now(),
        time_certain: true,
    })
    .await
    .unwrap();
    let mut ear = Ear::on(&f).await;
    void_decisions::decide(&f.p.owner, &request, Outcome::Reject, None, f.now())
        .await
        .unwrap();
    assert_eq!(ear.heard(), 1);
}

#[laravel::test]
async fn f014_sc006_a_save_that_fails_tells_nothing(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    let mut ear = Ear::on(&f).await;
    f.mark(&order, &[step("packed")]).await;
    assert_eq!(ear.heard(), 0);
    let failed: laravel::Result<()> = db::transaction(async |_| {
        app::services::queue_news::after_save(&order).await?;
        Err(Refusal::invalid("steps", "refused"))
    })
    .await;
    assert!(failed.is_err());
    assert_eq!(ear.heard(), 0);
}

#[laravel::test]
async fn f014_sc006_a_cycles_start_and_end_are_told(app: Application) {
    let f = floor(&app).await;
    let feed = app.resolve::<LiveFeed>().await;
    let mut ear = Ear::on(&f).await;
    let started = f.starts(&f.washer2).await;
    feed.cycle(Uuid::nil(), f.washer2.id, started).await;
    assert_eq!(ear.heard(), 1);
    f.wait(MIN);
    f.ends(&f.washer2, started).await;
    feed.cycle(Uuid::nil(), f.washer2.id, started).await;
    assert_eq!(ear.heard(), 1);
}

#[laravel::test]
async fn f014_sc006_the_live_feed_sends_the_shops_changes_only(app: Application) {
    let f = floor(&app).await;
    let news = app.resolve::<QueueNews>().await;
    let mut feed = news.subscribe();
    news.tell(f.p.other_shop.id);
    f.sell(1, 0, None).await;
    let shop = f.p.shop.id;
    assert!(LiveEvent::queue(shop, feed.recv().await.unwrap()).is_none());
    let event = LiveEvent::queue(shop, feed.recv().await.unwrap()).unwrap();
    let LiveEvent::Queue(body) = event else {
        panic!("a queue event");
    };
    assert_eq!(body.revision, news.revision(shop));
}
