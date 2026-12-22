use sea_orm::entity::prelude::*;

/// RAG-generated descriptive compliance explanation of soft-voting anomaly results,
/// persisted per `(academic_year, entity_type)`.
#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(schema_name = "compliance", table_name = "anomaly_rag_analyses")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub run_id: Uuid,
    pub soft_vote_run_id: Uuid,
    pub academic_year: String,
    pub entity_type: String,
    pub semesters: Json,
    pub total_scored: i32,
    pub flagged_count: i32,
    pub high_severity_count: i32,
    pub medium_severity_count: i32,
    pub low_severity_count: i32,
    pub summary_stats: Json,
    pub retrieval_query: String,
    pub citations: Json,
    pub explanation: String,
    pub llm_model: String,
    pub prompt_tokens: Option<i32>,
    pub new_tokens: Option<i32>,
    pub generation_ms: Option<i64>,
    pub created_at: Option<DateTime>,
    pub updated_at: Option<DateTime>,
    pub deleted_at: Option<DateTime>,
    pub sync_at: Option<DateTime>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
}

impl ActiveModelBehavior for ActiveModel {}
