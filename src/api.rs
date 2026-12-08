use axum::Router;

use crate::models::api::AppState;

mod controllers;
mod routers;

pub struct APIBuilder {
    pub app: Router<AppState>,
}

impl APIBuilder {
    pub fn new() -> Self {
        Self {
            app: Router::new(),
        }
    }

    pub fn root_routes(mut self) -> Self {
        self.app = self.app.route("/url-shortener", axum::routing::get(controllers::root));
        self
    }

    pub fn health_routes(mut self) -> Self {
        self.app = self
            .app
            .nest("/url-shortener", routers::register_health_routes());
        self
    }

    pub fn v1_routes(mut self) -> Self {
        self.app = self
            .app
            .nest("/url-shortener/api/v1", routers::register_v1_routes());
        self
    }

    pub fn short_routes(mut self) -> Self {
        self.app = self.app.merge(routers::register_short_routes());
        self
    }

    pub fn redirect_routes(mut self) -> Self {
        self.app = self.app.merge(routers::register_redirect_routes());
        self
    }

    pub fn build(self) -> Router<AppState> {
        self.app
    }
}
