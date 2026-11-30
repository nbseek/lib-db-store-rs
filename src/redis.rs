use anyhow::{Context, Result};
use redis::aio::{ConnectionManager, ConnectionManagerConfig};
use std::sync::OnceLock;

pub static REDIS: OnceLock<ConnectionManager> = OnceLock::new();
pub static REDIS_BLOCKING: OnceLock<Vec<ConnectionManager>> = OnceLock::new();

pub async fn init(block_num: Option<usize>) -> Result<()> {
    let redis_url = std::env::var("REDIS_URL").context("请设置环境变量 REDIS_URL")?;
    // 配置Redis
    let client = redis::Client::open(redis_url).map_err(|e| anyhow::anyhow!("Redis URL 错误: {}", e))?;

    // 常规链接
    let conn_manager = ConnectionManager::new(client.clone())
        .await
        .map_err(|e| anyhow::anyhow!("[常规]Redis 连接错误: {}", e))?;
    REDIS
        .set(conn_manager)
        .map_err(|_| anyhow::anyhow!("[常规]Redis初始化失败"))?;

    // 多阻塞链接
    let Some(block_num) = block_num else {
        return Ok(());
    };
    let mut block_connections = Vec::new();
    for i in 0..block_num {
        let conn_config = ConnectionManagerConfig::new().set_response_timeout(None);
        let conn_manager = ConnectionManager::new_with_config(client.clone(), conn_config)
            .await
            .map_err(|e| anyhow::anyhow!("[阻塞 {} ]Redis 连接错误: {}", i + 1, e))?;
        block_connections.push(conn_manager);
    }
    REDIS_BLOCKING
        .set(block_connections)
        .map_err(|_| anyhow::anyhow!("[阻塞]Redis初始化失败"))?;

    Ok(())
}

pub fn redis_conn() -> &'static ConnectionManager {
    REDIS.get().expect("[常规]Redis未初始化")
}

pub fn redis_blocking_conn(index: usize) -> &'static ConnectionManager {
    REDIS_BLOCKING
        .get()
        .and_then(|v| v.get(index - 1))
        .expect(&format!(
            "[阻塞 {} ]Redis阻塞连接未初始化或索引越界",
            index
        ))
}
