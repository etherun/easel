use std::collections::HashMap;
use std::sync::Arc;

use ::redis::RedisError;
use ::redis::Script;
use ::redis::aio::ConnectionManager;
use ::redis::cmd;
use tokio::sync::{Mutex, OnceCell};

const HGETALL_LUA: &str = r#"
    local flat_map = redis.call("hgetall", KEYS[1])
    if next(flat_map) ~= nil then
        redis.call("expire", KEYS[1], ARGV[1])
        return flat_map
    end
    return {}
"#;

const HMSET_LUA: &str = r#"
    local seconds = table.remove(ARGV, #ARGV)
    redis.call("hmset", KEYS[1], unpack(ARGV))
    redis.call("expire", KEYS[1], seconds)
"#;

pub type SharedSession = Arc<Session>;

pub struct Session {
    session_id: String,
    cache_map: Mutex<HashMap<String, String>>,
    session_map: OnceCell<HashMap<String, String>>,
    redis: ConnectionManager,
    expire_seconds: u64,
}

impl Session {
    pub fn new(session_id: String, redis: ConnectionManager, expire_seconds: u64) -> Self {
        Session {
            session_id,
            cache_map: Mutex::new(HashMap::new()),
            session_map: OnceCell::new(),
            redis,
            expire_seconds,
        }
    }

    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    pub async fn set(&self, key: impl Into<String>, value: impl Into<String>) {
        let mut cache = self.cache_map.lock().await;
        cache.insert(key.into(), value.into());
    }

    pub async fn get(&self, key: &str) -> Result<Option<String>, RedisError> {
        {
            let cache = self.cache_map.lock().await;
            if let Some(v) = cache.get(key) {
                return Ok(Some(v.clone()));
            }
        }
        let session_map = self.load().await?;
        Ok(session_map.get(key).cloned())
    }

    pub async fn load(&self) -> Result<&HashMap<String, String>, RedisError> {
        self.session_map
            .get_or_try_init(|| async {
                let flat = hgetall(&self.redis, &self.session_id, self.expire_seconds).await?;
                let mut map = HashMap::new();
                let mut iter = flat.into_iter();
                while let (Some(k), Some(v)) = (iter.next(), iter.next()) {
                    map.insert(k, v);
                }
                Ok(map)
            })
            .await
    }

    pub async fn is_empty(&self) -> Result<bool, RedisError> {
        let session_map = self.load().await?;
        Ok(session_map.is_empty())
    }

    pub async fn clear(&self) -> Result<(), RedisError> {
        let mut conn = self.redis.clone();
        cmd("DEL")
            .arg(&self.session_id)
            .query_async::<()>(&mut conn)
            .await?;
        Ok(())
    }

    pub async fn flush(&self) -> Result<(), RedisError> {
        let cache = {
            let mut cache = self.cache_map.lock().await;
            if cache.is_empty() {
                return Ok(());
            }
            std::mem::take(&mut *cache)
        };

        hmset(&self.redis, &self.session_id, &cache, self.expire_seconds).await?;
        Ok(())
    }
}

async fn hgetall(
    conn: &ConnectionManager,
    session_id: &str,
    expire_seconds: u64,
) -> Result<Vec<String>, RedisError> {
    let script = Script::new(HGETALL_LUA);
    let mut conn = conn.clone();
    let mut invocation = script.key(session_id);
    invocation.arg(expire_seconds);
    let flat: Vec<String> = invocation.invoke_async(&mut conn).await?;
    Ok(flat)
}

async fn hmset(
    conn: &ConnectionManager,
    session_id: &str,
    cache: &HashMap<String, String>,
    expire_seconds: u64,
) -> Result<(), RedisError> {
    let script = Script::new(HMSET_LUA);
    let mut conn = conn.clone();
    let mut invocation = script.key(session_id);
    for (k, v) in cache {
        invocation.arg(k).arg(v);
    }
    invocation.arg(expire_seconds);
    let _: () = invocation.invoke_async(&mut conn).await?;
    Ok(())
}
