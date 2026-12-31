use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use laravel::config::server::Server;
use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::TrustHosts;
use laravel::prelude::Inject;
use laravel::session::StartSession;
use laravel::{Application, inertia, model};

use crate::config::Wattlark;
use crate::http::middleware::{
    HIGHLIGHT_COOKIE, HandleInertiaRequests, security_headers, share_highlight, shop_hosts,
};
use crate::http::{api_errors, web_errors};
use crate::models::User;
use crate::routes;
use crate::services::recorder::rediscovery::Rediscovery;
use crate::services::recorder::{Deps, Recorder};
use crate::services::storage::{FreeSpace, STORAGE_CHECK_MS, StorageMonitor};
use crate::services::{
    AuditGate, Clock, Drivers, LiveFeed, NetDiag, OfferedApp, QueueNews, Scans, SecretBox,
    SetupCode, SystemClock,
};
use crate::services::{
    name_retention, photo_drafts, photo_retention, releases, retention, setup_code,
};
use crate::support::disk_free_space::DiskFreeSpace;
use crate::support::fake::check_meters;
use crate::support::instance_lock::InstanceLock;
use crate::support::os_net_diag::OsNetDiag;
use crate::support::os_networks::OsNetworks;
use crate::support::shelly::{ShellyDriver, ShellyFinder};
use crate::support::tls_front::{TlsFront, identity_dir};
use crate::support::tplink::{self, TplinkDriver, TplinkFinder};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|app| {
            app.singleton(async |app| {
                let path = app.config().section::<Wattlark>().key_path.clone();
                let (secrets, _created) = SecretBox::load_or_create(std::path::Path::new(&path))?;
                Ok(secrets)
            });
            app.singleton(async |app| {
                let wattlark = app.config().section::<Wattlark>();
                if wattlark.simulated {
                    return Ok(check_meters::drivers());
                }
                let transports =
                    tplink::transports(&wattlark.transports).map_err(std::io::Error::other)?;
                Ok(Drivers::new()
                    .with_meters(Arc::new(TplinkDriver::new(transports)))
                    .with_finder(Arc::new(TplinkFinder::default()))
                    .with_meters(Arc::new(ShellyDriver))
                    .with_finder(Arc::new(ShellyFinder::default()))
                    .with_networks(Arc::new(OsNetworks)))
            });
            app.instance_as(Arc::new(SystemClock::default()) as Arc<dyn Clock>);
            app.instance_as(Arc::new(OsNetDiag::system()) as Arc<dyn NetDiag>);
            app.singleton(async |app| {
                Ok(QueueNews::new(app.resolve::<dyn Clock>().await?.wall_ms()))
            });
            app.singleton(async |app| {
                let queue = (*app.resolve::<QueueNews>().await?).clone();
                Ok(LiveFeed::new(app.resolve::<dyn Clock>().await?, queue))
            });
            app.instance(Scans::default());
            app.instance(AuditGate::default());
            app.instance(SetupCode::default());
            app.instance(TlsFront::default());
            app.singleton(async |app| {
                let dir = app.config().section::<Wattlark>().data_dir.clone();
                let free = Arc::new(DiskFreeSpace(dir.into())) as Arc<dyn FreeSpace>;
                Ok(StorageMonitor::new(free))
            });
            app.singleton(async |app| {
                let path = app.config().section::<Wattlark>().lock_path.clone();
                Ok(InstanceLock::acquire(std::path::Path::new(&path))?)
            });
            app.singleton(async |app| {
                let dir = app.config().section::<Wattlark>().app_dir.clone();
                Ok(OfferedApp::at(std::path::Path::new(&dir)))
            });
            app.singleton(async |app| {
                let deps = Deps {
                    clock: app.resolve::<dyn Clock>().await?,
                    drivers: (*app.resolve::<Drivers>().await?).clone(),
                    live: (*app.resolve::<LiveFeed>().await?).clone(),
                    net_diag: app.resolve::<dyn NetDiag>().await?,
                    rediscovery: Rediscovery::default(),
                };
                let secrets = (*app.resolve::<SecretBox>().await?).clone();
                Ok(Recorder::new(deps, secrets))
            });
        })
        .with_ticks(|ticks, _| {
            ticks
                .every(Duration::from_secs(1), recorder_tick)
                .name("recorder")
                .immediately()
                .when(|host| host.is_server());
            ticks
                .every(ms(retention::RETENTION_EVERY_MS), retention_tick)
                .name("retention")
                .immediately()
                .when(|host| host.is_server());
            ticks
                .every(ms(STORAGE_CHECK_MS), storage_tick)
                .name("storage")
                .immediately()
                .when(|host| host.is_server());
            // It asks once a day; the hour only says how soon after that.
            ticks
                .every(Duration::from_secs(3600), releases::look)
                .name("releases")
                .immediately()
                .when(|host| host.is_server());
            // Phones reach the server only once an owner can enrol them (010 research R2).
            ticks
                .every(Duration::from_secs(5), tls_front_tick)
                .name("tls-front")
                .immediately()
                .when(|host| host.is_server());
            // Never due in practice; it exists to stop the pollers once, at shutdown.
            ticks
                .every(Duration::from_secs(365 * 24 * 3600), recorder_shutdown)
                .name("recorder-shutdown")
                .when(|host| host.is_server())
                .run_on_shutdown();
        })
        .booted(async |app| {
            // The host is set only after boot, so the command name tells a server apart; refusing
            // here stops a second server before it binds or polls.
            if std::env::args().nth(1).as_deref() == Some("serve") {
                app.resolve::<InstanceLock>().await?;
                // A loose master key stops the server here, not at every recorder tick.
                app.resolve::<SecretBox>().await?;
                // Read now, so that the log of the start says what is wrong with it.
                app.resolve::<OfferedApp>().await?;
                // A broken chain refuses configuration changes until it verifies again.
                app.resolve::<AuditGate>().await?.verify().await?;
                // A shipped profile file that drifted from its stored version stops the server.
                crate::models::ApplianceProfile::sync_shipped().await?;
                if !User::query().exists().await? {
                    let code = app.resolve::<SetupCode>().await?.issue();
                    // Not through the log: a log can be filtered, stored and sent on.
                    eprint!("{}", setup_code::announcement(&code, serve_port()));
                }
            }
            Ok(())
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.remove::<TrustHosts>().prepend(shop_hosts);
            // Only the TLS front on this machine may say who the client is.
            middleware.trust_proxies(["127.0.0.1/32", "::1/128"]);
            middleware.replace(EncryptCookies::except([HIGHLIGHT_COOKIE]));
            middleware.web(|web| {
                web.prepend(security_headers);
                web.append(share_highlight);
                web.append(inertia::middleware(HandleInertiaRequests));
            });
            // The 001 API is the owner's, behind the same session as the screens; it takes no
            // CSRF token, as before (compat.md §5).
            middleware.api(|api| {
                api.prepend(security_headers);
                api.append(EncryptCookies::default());
                api.append(StartSession);
            });
        })
        .with_errors(|errors, _| {
            errors.dont_flash(["setup_code"]);
            errors.render(web_errors::refused);
            errors.respond(api_errors::respond);
        })
}

async fn recorder_tick(recorder: Inject<Recorder>) -> laravel::Result<()> {
    recorder.tick().await
}

/// All run every day: a failure of one must not keep what the others erase.
async fn retention_tick(clock: Inject<dyn Clock>) -> laravel::Result<()> {
    let readings = retention::run(clock.wall_ms()).await;
    let receipts = photo_retention::of_receipts(clock.wall_ms()).await;
    let photos = photo_retention::of_services(clock.wall_ms()).await;
    let drafts = photo_drafts::remove_old(clock.wall_ms()).await;
    let names = name_retention::run(clock.wall_ms()).await;
    let r = readings?;
    if r.deleted > 0 {
        tracing::info!(minutes = r.minutes, deleted = r.deleted, "retention");
    }
    let erased = receipts?;
    if erased > 0 {
        tracing::info!(erased, "receipt photos");
    }
    let erased = photos?;
    if erased > 0 {
        tracing::info!(erased, "service photos");
    }
    drafts?;
    let deleted = names?;
    if deleted > 0 {
        tracing::info!(deleted, "customer names");
    }
    Ok(())
}

async fn storage_tick(
    storage: Inject<StorageMonitor>,
    clock: Inject<dyn Clock>,
) -> laravel::Result<()> {
    storage.check(clock.wall_ms()).await.map(drop)
}

/// `serve --port` wins over the configuration, which does not show it.
fn serve_port() -> u16 {
    let args: Vec<String> = std::env::args().collect();
    let given = args
        .iter()
        .enumerate()
        .find_map(|(at, arg)| match arg.as_str() {
            "--port" => args.get(at + 1).map(String::as_str),
            arg => arg.strip_prefix("--port="),
        });
    given
        .and_then(|port| port.parse().ok())
        .unwrap_or_else(|| laravel::config::config().section::<Server>().port)
}

fn ms(v: i64) -> Duration {
    Duration::from_millis(v as u64)
}

async fn recorder_shutdown(recorder: Inject<Recorder>, front: Inject<TlsFront>) {
    recorder.stop_all().await;
    front.stop().await;
}

async fn tls_front_tick(front: Inject<TlsFront>) -> laravel::Result<()> {
    if front.is_running() || !User::query().exists().await? {
        return Ok(());
    }
    let config = laravel::config::config();
    let wattlark = config.section::<Wattlark>();
    let upstream = SocketAddr::from(([127, 0, 0, 1], config.section::<Server>().port));
    let bind = SocketAddr::from(([0, 0, 0, 0], wattlark.tls_port));
    Ok(front.start(&identity_dir(), bind, upstream).await?)
}

pub fn create() -> Application {
    configure().create()
}
