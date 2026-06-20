use serde::Serialize;

#[derive(Serialize)]
pub struct ApiResponse {
    pub status: &'static str,
    pub data: serde_json::Value,
}

impl ApiResponse {
    pub fn success<T: Serialize>(data: T) -> Self {
        ApiResponse {
            status: "success",
            data: serde_json::to_value(data).unwrap_or(serde_json::Value::Null),
        }
    }

    pub fn success_null() -> Self {
        ApiResponse {
            status: "success",
            data: serde_json::Value::Null,
        }
    }
}
