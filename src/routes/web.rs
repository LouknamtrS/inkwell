use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::articles;
use crate::http::handlers::auth::{password_reset_links, password_resets, registrations, sessions};
use crate::http::handlers::dashboard;

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/forgot-password", password_reset_links::create);
        route.post("/forgot-password", password_reset_links::store);
        route.get("/reset-password/{token}", password_resets::create);
        route.post("/reset-password", password_resets::store);
    });

    route.get("/", articles::index);

    route.middleware(Authenticate).group(|route| {
        route.get("/stories/create", articles::create_page);
        route.get("/dashboard", dashboard::show);
        route.post("/logout", sessions::destroy);
        route.get("/my/stories", articles::mine);
        route.post("/stories", articles::store);
        route.get("/my/stories/{id}/edit", articles::edit);
        route.put("/my/stories/{id}", articles::update);
        route.post("/my/stories/{id}/publish", articles::publish);
        route.delete("/my/stories/{id}", articles::destroy);
    });

    route.get("/stories/{id}", articles::show);

    route.fallback(async || laravel::abort(404));
}
