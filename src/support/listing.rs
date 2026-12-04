//! Helpers shared by soul's `{success, data: {<items>, pagination}}` list endpoints.

use serde::Serialize;

/// soul's `{page, limit, total, totalPages}`.
#[derive(Debug, Serialize)]
pub struct Pagination {
    pub page: u64,
    pub limit: u64,
    pub total: u64,
    #[serde(rename = "totalPages")]
    pub total_pages: u64,
}

impl<T> From<&laravel::pagination::Paginator<T>> for Pagination {
    fn from(page: &laravel::pagination::Paginator<T>) -> Self {
        Self {
            page: page.current_page(),
            limit: page.per_page(),
            total: page.total(),
            total_pages: page.last_page(),
        }
    }
}

/// Query string flags read like PHP's `$request->boolean()`.
pub fn php_boolean(value: &str) -> bool {
    matches!(value.to_ascii_lowercase().as_str(), "1" | "true" | "on" | "yes")
}

/// soul's `$request->input('limit', 10)` handed to `paginate()`, where `0` means the model's 15.
pub fn per_page(limit: Option<&str>) -> u64 {
    match limit.map(|limit| limit.trim().parse::<u64>()) {
        Some(Ok(0)) => 15,
        Some(Ok(limit)) => limit,
        _ => 10,
    }
}
