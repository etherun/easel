mod nacos;

use std::env;
use std::path::PathBuf;

use serde::Deserialize;

pub use nacos::fetch_nacos_config;

#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    pub current_env: String,
    pub server: ServerConfig,
    pub nacos: NacosConfig,
    pub db: DatabaseConfig,
    pub redis: RedisConfig,
    pub session: SessionConfig,
    pub request_loglevel: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NacosConfig {
    pub enabled: bool,
    pub server_url: String,
    pub namespace_id: String,
    pub data_id: String,
    pub group: String,
    #[serde(default)]
    pub access_key: String,
    #[serde(default)]
    pub secret_key: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub driver: String,
    pub host: String,
    pub port: u16,
    pub user: String,
    #[serde(default)]
    pub password: String,
    pub database: String,
    pub pool_size: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RedisConfig {
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    pub host: String,
    pub port: u16,
    pub session_db_num: u8,
    pub db_num: u8,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SessionConfig {
    pub name: String,
    pub expire_seconds: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    #[serde(default)]
    pub allowed_origins: Vec<String>,
}

impl Settings {
    pub fn database_url(&self) -> String {
        format!(
            "{}://{}:{}@{}:{}/{}",
            self.db.driver,
            self.db.user,
            urlencoding::encode(&self.db.password),
            self.db.host,
            self.db.port,
            self.db.database
        )
    }

    pub fn session_redis_url(&self) -> String {
        if self.redis.password.is_empty() {
            format!(
                "redis://{}:{}/{}",
                self.redis.host, self.redis.port, self.redis.session_db_num
            )
        } else {
            format!(
                "redis://{}:{}@{}:{}/{}",
                self.redis.username,
                urlencoding::encode(&self.redis.password),
                self.redis.host,
                self.redis.port,
                self.redis.session_db_num
            )
        }
    }

    pub fn is_prod_env(&self) -> bool {
        self.current_env.to_lowercase() == "prod"
    }

    pub async fn load() -> Result<Self, crate::core::error::AppError> {
        let env = env::var("ENV").unwrap_or_else(|_| "dev".to_string());

        let config_dir = Self::config_dir();

        let mut settings: toml::Value = if config_dir.join("default.toml").exists() {
            let content =
                std::fs::read_to_string(config_dir.join("default.toml")).map_err(|e| {
                    crate::core::error::AppError::internal(format!(
                        "Failed to read default.toml: {}",
                        e
                    ))
                })?;
            content.parse::<toml::Value>().map_err(|e| {
                crate::core::error::AppError::internal(format!(
                    "Failed to parse default.toml: {}",
                    e
                ))
            })?
        } else {
            toml::Value::Table(toml::value::Table::new())
        };

        let env_file = config_dir.join(format!("{}.toml", env));
        if env_file.exists() {
            let content = std::fs::read_to_string(&env_file).map_err(|e| {
                crate::core::error::AppError::internal(format!(
                    "Failed to read {}.toml: {}",
                    env, e
                ))
            })?;
            let env_value: toml::Value = content.parse().map_err(|e| {
                crate::core::error::AppError::internal(format!(
                    "Failed to parse {}.toml: {}",
                    env, e
                ))
            })?;
            merge_toml(&mut settings, env_value);
        }

        if let Some(table) = settings.as_table_mut() {
            if let Some(env_val) = table.get_mut("current_env") {
                *env_val = toml::Value::String(env.clone());
            } else {
                table.insert("current_env".to_string(), toml::Value::String(env.clone()));
            }
        }

        if let Some(table) = settings.as_table_mut()
            && let Some(nacos) = table.get_mut("nacos").and_then(|v| v.as_table_mut())
        {
            if let Ok(val) = env::var("NACOS_ACCESS_KEY") {
                nacos.insert("access_key".to_string(), toml::Value::String(val));
            }
            if let Ok(val) = env::var("NACOS_SECRET_KEY") {
                nacos.insert("secret_key".to_string(), toml::Value::String(val));
            }
        }

        let mut typed: Settings = settings.clone().try_into().map_err(|e| {
            crate::core::error::AppError::internal(format!("Failed to deserialize config: {}", e))
        })?;

        if typed.nacos.enabled {
            tracing::info!("Fetching config from Nacos...");
            if let Ok(nacos_value) = fetch_nacos_config(&typed.nacos).await {
                if let Some(obj) = nacos_value.as_object() {
                    let db = &typed.db;
                    let redis = &typed.redis;
                    let session = &typed.session;

                    let mut merged = serde_json::json!({
                        "current_env": typed.current_env,
                        "request_loglevel": typed.request_loglevel,
                        "server": {
                            "allowed_origins": typed.server.allowed_origins,
                        },
                        "nacos": {
                            "enabled": typed.nacos.enabled,
                            "server_url": typed.nacos.server_url,
                            "namespace_id": typed.nacos.namespace_id,
                            "data_id": typed.nacos.data_id,
                            "group": typed.nacos.group,
                            "access_key": typed.nacos.access_key,
                            "secret_key": typed.nacos.secret_key,
                        },
                        "db": {
                            "driver": obj.get("DB_DRIVER").and_then(|v| v.as_str()).unwrap_or(&db.driver),
                            "host": obj.get("DB_HOST").and_then(|v| v.as_str()).unwrap_or(&db.host),
                            "port": obj.get("DB_PORT").and_then(|v| v.as_u64()).unwrap_or(db.port as u64),
                            "user": obj.get("DB_USER").and_then(|v| v.as_str()).unwrap_or(&db.user),
                            "password": obj.get("DB_PASSWORD").and_then(|v| v.as_str()).unwrap_or(&db.password),
                            "database": obj.get("DB_DATABASE").and_then(|v| v.as_str()).unwrap_or(&db.database),
                            "pool_size": obj.get("DB_POOL_SIZE").and_then(|v| v.as_u64()).unwrap_or(db.pool_size as u64),
                        },
                        "redis": {
                            "username": obj.get("REDIS_USERNAME").and_then(|v| v.as_str()).unwrap_or(&redis.username),
                            "password": obj.get("REDIS_PASSWORD").and_then(|v| v.as_str()).unwrap_or(&redis.password),
                            "host": obj.get("REDIS_HOST").and_then(|v| v.as_str()).unwrap_or(&redis.host),
                            "port": obj.get("REDIS_PORT").and_then(|v| v.as_u64()).unwrap_or(redis.port as u64),
                            "session_db_num": obj.get("REDIS_SESSION_DB_NUM").and_then(|v| v.as_u64()).unwrap_or(redis.session_db_num as u64),
                            "db_num": obj.get("REDIS_DB_NUM").and_then(|v| v.as_u64()).unwrap_or(redis.db_num as u64),
                        },
                        "session": {
                            "name": obj.get("SESSION_NAME").and_then(|v| v.as_str()).unwrap_or(&session.name),
                            "expire_seconds": obj.get("EXPIRE_SECONDS").and_then(|v| v.as_u64()).unwrap_or(session.expire_seconds),
                        }
                    });

                    if let Some(loglevel) = obj.get("REQUEST_LOGLEVEL").and_then(|v| v.as_str()) {
                        merged["request_loglevel"] =
                            serde_json::Value::String(loglevel.to_string());
                    }

                    typed = serde_json::from_value(merged).map_err(|e| {
                        crate::core::error::AppError::internal(format!(
                            "Failed to parse Nacos config: {}",
                            e
                        ))
                    })?;
                }
                tracing::info!("Nacos config loaded successfully");
            } else {
                tracing::warn!("Failed to fetch Nacos config, using file-based config");
            }
        }

        Ok(typed)
    }

    fn config_dir() -> PathBuf {
        if let Ok(dir) = env::var("EASEL_CONFIG_DIR") {
            return PathBuf::from(dir);
        }
        PathBuf::from("config")
    }
}

fn merge_toml(base: &mut toml::Value, override_val: toml::Value) {
    if let (Some(base_table), Some(override_table)) = (base.as_table_mut(), override_val.as_table())
    {
        for (key, val) in override_table {
            if let Some(existing) = base_table.get_mut(key)
                && existing.is_table()
                && val.is_table()
            {
                merge_toml(existing, val.clone());
                continue;
            }
            base_table.insert(key.clone(), val.clone());
        }
    }
}
