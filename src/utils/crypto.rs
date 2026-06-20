use md5::{Digest, Md5};
use rand::RngCore;
use subtle::ConstantTimeEq;

pub fn generate_salt() -> String {
    let uuid_hex = uuid::Uuid::new_v4().simple().to_string();
    hex::encode(Md5::digest(uuid_hex.as_bytes()))
}

pub fn hash_password(password: &str, salt: &str) -> String {
    let input = format!("{}{}", password, salt);
    hex::encode(Md5::digest(input.as_bytes()))
}

pub fn generate_password(password: &str) -> (String, String) {
    let salt = generate_salt();
    let hash = hash_password(password, &salt);
    (hash, salt)
}

pub fn verify_password(password: &str, salt: &str, hashed: &str) -> bool {
    let computed = hash_password(password, salt);
    computed.as_bytes().ct_eq(hashed.as_bytes()).into()
}

pub fn generate_session_id() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}
