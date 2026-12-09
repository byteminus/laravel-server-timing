# Laravel Server Timing

Report the time a request spends in your Laravel Rust or Tower application before its response headers are ready. The middleware appends one `app` metric to `Server-Timing`, preserving metrics already present on the response.

## Install from GitHub

```sh
cargo add laravel-server-timing --git https://github.com/byteminus/laravel-server-timing --tag v1.0.0
```

The GitHub tag is unchanged. The crates.io release uses the package name `byteminus-laravel-server-timing` and retains the Rust import name `laravel_server_timing`.

## Laravel Rust

Add the layer to the middleware configuration in `src/app.rs`:

```rust
use laravel::http::layer;
use laravel::prelude::*;
use laravel_server_timing::ServerTimingLayer;

fn add_application_timing() {
    let _ = Application::configure().with_middleware(|middleware, config| {
        if config.app.debug {
            middleware.prepend(layer(ServerTimingLayer));
        }
    });
}
```

Keep the rest of your existing application builder chain. The example enables timing in debug mode, where tools such as browser developer tools can show the metric. For Axum, use `Router::layer(ServerTimingLayer)`.

```sh
curl -i http://localhost:8000/
```

A response may include `Server-Timing: app;dur=14.382`, meaning 14.382 milliseconds. Timing starts when the layer calls the application, uses a monotonic clock and ends when response headers become available. Time spent waiting before the call, streaming the response body, or in transit falls outside the metric. The fixed label and numerical representation bound the header value. Durations above one hour are reported as one hour.

Timing headers expose application performance information to clients. Enable the layer where that disclosure is appropriate. Install it once per request path to avoid duplicate `app` metrics.

Run `cargo test --all-targets` to verify formatting and Axum response behavior.

MIT licensed. An independent Byteminus package.


See the package documentation for Laravel Rust integration. This release documents compatibility with the Laravel Rust 0.2 API.
