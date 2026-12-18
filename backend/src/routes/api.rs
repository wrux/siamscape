use laravel::prelude::*;

use crate::http::handlers::{accounts, characters, hiscores, password_recoveries, passwords, sessions, test_accounts, tickets};

pub fn routes(route: &mut Router) {
    route.post("/session", sessions::show);
    route.post("/login", sessions::store);
    route.post("/logout", sessions::destroy);
    route.post("/register", accounts::store);
    route.post("/password", passwords::update);
    route.post("/recover", password_recoveries::store);
    route.post("/demo", test_accounts::store);
    route.post("/ticket", tickets::store);
    route.post("/hiscores", hiscores::show);
    route.post("/characters", characters::index);
}
