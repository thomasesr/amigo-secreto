use sqlx::SqlitePool;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    /// Set the `Secure` flag on session cookies. Off by default so the app
    /// still works over plain HTTP on a LAN; turn on when behind TLS.
    pub secure_cookies: bool,
}
