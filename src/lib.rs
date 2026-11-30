#[cfg(feature = "redis")]
mod redis;

#[cfg(feature = "redis")]
pub use redis::init as redis_init;

#[cfg(feature = "redis")]
pub use redis::redis_conn;

#[cfg(feature = "redis")]
pub use redis::redis_blocking_conn;
