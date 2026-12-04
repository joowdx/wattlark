use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::Wattlark;
use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;
use crate::services::{Drivers, SecretBox};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|app| {
            app.singleton(async |app| {
                let path = app.config().section::<Wattlark>().key_path.clone();
                let (secrets, _created) = SecretBox::load_or_create(std::path::Path::new(&path))?;
                Ok(secrets)
            });
            // The TP-Link driver and scanner are added with the transports (T039).
            app.instance(Drivers::new());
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
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
