//! 028 SC-003: the update of a shop that runs on 0.2.0 changes nothing in it. Its services are in the
//! queue Services, with the steps they had, and no row has a value that it did not have.

use crate::common::shop_0_1_0;

use app::models::{Movement, OwnQueue, QueueEntry, QueueStep, Sale, Shop, SoldItem};
use laravel::db::sqlx::Connection;
use laravel::testing::prelude::*;
use shop_0_1_0::{Computer, history_agrees, opened, same_rows, texts, updated_of};

const SHOPS: [(&str, &str); 2] = [
    ("0.1.0", include_str!("fixtures/shop_0_1_0.sql")),
    ("0.2.0", include_str!("fixtures/shop_027.sql")),
];

async fn asked(computer: &Computer, sql: &str) -> Vec<String> {
    let mut file = opened(&computer.database()).await;
    let answer = texts(&mut file, sql).await;
    file.close().await.unwrap();
    answer
}

#[laravel::test]
async fn f028_sc003_an_updated_shop_has_its_queue_and_keeps_every_row(_app: Application) {
    for (release, sql) in SHOPS {
        let (computer, before) = updated_of(sql).await;
        same_rows(&computer.database(), &before).await;
        let new = "SELECT id FROM catalogue_items WHERE queue_id IS NOT NULL
            UNION ALL SELECT id FROM sale_lines WHERE queue_id IS NOT NULL
            UNION ALL SELECT id FROM sale_line_parts WHERE queue_id IS NOT NULL
            UNION ALL SELECT id FROM sale_add_ons WHERE queue_id IS NOT NULL
            UNION ALL SELECT id FROM queue_entries
                WHERE queue_id IS NOT NULL OR step_name IS NOT NULL OR leaves_some = 1
            UNION ALL SELECT entry_id FROM entry_things
            UNION ALL SELECT id FROM shops
                WHERE kind_order IS NOT NULL OR meter_networks IS NOT NULL";
        assert!(asked(&computer, new).await.is_empty(), "{release}");
        let broken = "SELECT \"table\" FROM pragma_foreign_key_check";
        assert!(asked(&computer, broken).await.is_empty(), "{release}");
        let queues = "SELECT q.name || ': ' || group_concat(s.name, ', ' ORDER BY s.place)
            FROM shops h JOIN queues q ON q.id = h.id JOIN queue_steps s ON s.queue_id = q.id
            WHERE s.place = 0 OR s.id = h.id GROUP BY q.id";
        let shops = asked(&computer, "SELECT id FROM shops").await.len();
        assert_eq!(
            asked(&computer, queues).await,
            vec!["Services: To do, In progress"; shops],
            "{release}"
        );

        let running = computer.start(0).await;
        let answer = running.app.get("/up").await;
        running.stop().await;
        answer.assert_ok();
        history_agrees(&computer.app()).await;
    }
}

#[laravel::test]
async fn f028_sc003_what_was_sold_and_marked_before_is_read_in_that_queue(_app: Application) {
    let (computer, _) = updated_of(SHOPS[1].1).await;
    let app = computer.app();
    app.scope(async || {
        let shop = Shop::query().first_or_fail().await.unwrap().id;
        let sales = Sale::query().get().await.unwrap();
        let sold = SoldItem::of_sales(sales.iter().map(|s| s.id))
            .await
            .unwrap();
        let sold: Vec<_> = sold.into_values().flatten().collect();
        assert!(sold.iter().any(|i| i.tracked) && sold.iter().any(|i| !i.tracked));
        for item in sold {
            assert_eq!(item.queue_id, item.tracked.then_some(shop), "{}", item.name);
        }

        let queues = OwnQueue::all_of(shop).await.unwrap();
        let first = queues[0].first_step().unwrap().id;
        let entries = QueueEntry::query().get().await.unwrap();
        let moved = |step| entries.iter().filter(move |e| e.step == step);
        assert!(moved(QueueStep::Started).count() > 0 && moved(QueueStep::Finished).count() > 0);
        for entry in &entries {
            let expected = match entry.step {
                QueueStep::Started => Some((first, Some(shop))),
                QueueStep::Finished => Some((shop, None)),
                _ => None,
            };
            let expected = expected.map(|(from, to)| Movement {
                queue: shop,
                from,
                to,
            });
            assert_eq!(Movement::of(entry, &queues), expected);
        }
    })
    .await;
}
