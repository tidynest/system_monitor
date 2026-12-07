//! HTTP route configuration module
//!
//! Defines all web endpoints for the system monitor application.

pub mod dashboard;
pub mod metrics;

use actix_web::web;

/// Configure all application routes
///
/// # Routes
/// - `/` - Main dashboard page
/// - `/metrics/stream` - SSE endpoint for real-time metrics
/// - `/metrics/processes` - Process list endpoint
/// - `/metrics/disks` - Disk usage endpoint
/// - `/metrics/network` - Network statistics endpoint
pub fn configure(cfg: &mut web::ServiceConfig) {
    // Registered straight on the app, not under `web::scope("")`: an empty
    // scope matches every path and answers 404 itself, so services added after
    // it, such as the `/static` files in `main.rs`, were never reached.
    cfg.route("/", web::get().to(dashboard::dashboard_page))
        .route("/metrics/stream", web::get().to(metrics::metrics_stream))
        .route("/metrics/processes", web::get().to(metrics::get_processes))
        .route("/metrics/disks", web::get().to(metrics::get_disks))
        .route("/metrics/network", web::get().to(metrics::get_network));
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{App, HttpResponse, http::StatusCode, test};

    #[actix_web::test]
    async fn paths_outside_the_routes_reach_later_services() {
        let app = test::init_service(
            App::new()
                .configure(configure)
                .route("/static/probe", web::get().to(HttpResponse::Ok)),
        )
        .await;

        for (path, expected) in [
            ("/", StatusCode::OK),
            ("/static/probe", StatusCode::OK),
            ("/missing", StatusCode::NOT_FOUND),
        ] {
            let request = test::TestRequest::get().uri(path).to_request();
            assert_eq!(
                test::call_service(&app, request).await.status(),
                expected,
                "{path}"
            );
        }
    }
}
