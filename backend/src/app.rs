use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::Application;

use crate::http::middleware::gateway_only;
use crate::{routes, world};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_routing(|routing, _| {
            routing.api(routes::api::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.api(|api| {
                api.append(gateway_only);
            });
        })
        .with_ticks(|ticks, _| {
            ticks
                .every(1.seconds(), world::supervise)
                .name("world:supervise")
                .immediately()
                .when(|host| host.is_server());

            // Only its shutdown run matters: it saves every character before the process exits...
            ticks
                .every((24 * 365).hours(), world::stop)
                .name("world:stop")
                .run_on_shutdown()
                .when(|host| host.is_server());
        })
}

pub fn create() -> Application {
    configure().create()
}
