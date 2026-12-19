use laravel::prelude::*;

use crate::http::handlers::lab;

pub fn routes(route: &mut Router) {
    route.get("lab/scope-bindings", lab::scope_bindings);
}
