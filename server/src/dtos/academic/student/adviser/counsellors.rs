use serde::{Deserialize, Serialize};
use salvo::oapi::ToSchema;
use uuid::Uuid;
use validator::Validate;
use chrono::{NaiveDate, NaiveDateTime};


#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, Default)]
pub struct CounsellorQuery {
    pub page: Option<u64>,
    pub page_size: Option<u64>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
pub struct CounsellorResponse {
    pub id: Uuid,
    pub decree_id: Uuid,
    pub student_id: Uuid,
    pub lecturer_id: Uuid,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub deleted_at: Option<NaiveDateTime>,
    pub sync_at: Option<NaiveDateTime>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    /// Filled from the referenced lecturer and decree; `None` when the record is missing
    pub lecturer_name: Option<String>,
    pub lecturer_nidn: Option<String>,
    pub decree_number: Option<String>,
    pub decree_date: Option<NaiveDate>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, Validate)]
pub struct CreateCounsellorRequest {
    pub decree_id: Uuid,
    pub student_id: Uuid,
    pub lecturer_id: Uuid,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, Validate)]
pub struct UpdateCounsellorRequest {
    pub decree_id: Option<Uuid>,
    pub student_id: Option<Uuid>,
    pub lecturer_id: Option<Uuid>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
pub struct PaginatedCounsellorResponse {
    pub data: Vec<CounsellorResponse>,
    pub total: u64,
    pub page: u64,
    pub page_size: u64,
    pub total_pages: u64,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, Default)]
pub struct CounsellorOptionRequest {
    pub search: Option<String>,
    pub decree_id: Option<Uuid>,
    pub student_id: Option<Uuid>,
    pub lecturer_id: Option<Uuid>,
}
