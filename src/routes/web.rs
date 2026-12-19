use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{books, quotes, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("books", books::index);
    route.get("books/create", books::create);
    route.post("books", books::store);
    route.get("books/{book}", books::show);

    route.post("books/{book}/quotes", quotes::store);
    route
        .delete("books/{book}/quotes/{quote}", quotes::destroy)
        .scope_bindings();

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
