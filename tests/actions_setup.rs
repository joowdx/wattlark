//! First-run owner setup (001 FR-021): once only, password hashed, audited without it.

use crate::common;

use app::actions::setup;
use app::services::Secret;
use common::{data, last_audit_of, refused};
use laravel::testing::prelude::*;

#[laravel::test]
async fn f001_fr021_the_owner_is_created_once(_app: Application) {
    let now = app::support::now_ms();
    let pw = || Secret::new("correct horse battery".into());
    let owner = setup::create_owner("owner".into(), pw(), now)
        .await
        .unwrap();
    assert!(laravel::hash::check("correct horse battery", owner.password.as_str()).await);
    let e = last_audit_of("user").await;
    assert_eq!(e.actor_user_id, None);
    assert_eq!(data(&e)["password"], "<set>");
    assert!(!e.data.contains("correct horse"));

    assert_eq!(
        refused(setup::create_owner("second".into(), pw(), now).await),
        (409, "already_set_up")
    );
}
