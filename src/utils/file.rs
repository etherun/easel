use std::path::PathBuf;

use md5::{Digest, Md5};

use crate::core::error::AppError;

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub async fn save(contents: &[u8]) -> Result<String, AppError> {
    let checksum = hex::encode(Md5::digest(contents));
    let dir = project_root().join("cache").join(&checksum[..2]);

    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| AppError::internal(format!("Failed to create cache dir: {}", e)))?;

    let file_path = dir.join(&checksum[2..]);
    tokio::fs::write(&file_path, contents)
        .await
        .map_err(|e| AppError::internal(format!("Failed to write cache file: {}", e)))?;

    Ok(checksum)
}

pub async fn get_content(image_hash: &str) -> Result<Vec<u8>, AppError> {
    let file_path = project_root()
        .join("cache")
        .join(&image_hash[..2])
        .join(&image_hash[2..]);

    if !file_path.exists() {
        return Err(AppError::internal("Image of thread is not exists"));
    }

    let contents = tokio::fs::read(&file_path)
        .await
        .map_err(|e| AppError::internal(format!("Failed to read cache file: {}", e)))?;

    Ok(contents)
}
