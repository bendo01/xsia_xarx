use serde::Deserialize;

/// A list response, as in the server's `Paginated*Response` types.
#[derive(Debug, Clone, Deserialize)]
#[allow(dead_code)]
pub struct Page<T> {
    pub data: Vec<T>,
    pub total: u64,
    pub page: u64,
    pub page_size: u64,
    pub total_pages: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::auth::Role;

    #[test]
    fn parses_a_paginated_body() {
        let body = r#"{"data":[{"id":"r1","name":"Dosen"}],"total":11,"page":2,"page_size":10,"total_pages":2}"#;
        let page: Page<Role> = serde_json::from_str(body).unwrap();
        assert_eq!((page.data.len(), page.total, page.page, page.page_size, page.total_pages), (1, 11, 2, 10, 2));
    }
}
