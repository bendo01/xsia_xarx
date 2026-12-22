use sea_orm::entity::prelude::*;

/// Soft-voting ensemble result consumed from saved `anomaly_detector_scores` rows,
/// clustered by academic year and semester.
#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(schema_name = "compliance", table_name = "anomaly_soft_votes")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub run_id: Uuid,
    pub iforest_run_id: Option<Uuid>,
    pub lof_run_id: Option<Uuid>,
    pub autoencoder_run_id: Option<Uuid>,
    pub academic_year_id: Option<Uuid>,
    pub academic_year: String,
    pub semester: String,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub iforest_rank: Option<f64>,
    pub lof_rank: Option<f64>,
    pub autoencoder_rank: Option<f64>,
    pub vote_score: f64,
    pub severity: String,
    pub is_flagged: bool,
    pub features: Option<Json>,
    pub weights: Json,
    pub created_at: Option<DateTime>,
    pub updated_at: Option<DateTime>,
    pub deleted_at: Option<DateTime>,
    pub sync_at: Option<DateTime>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
}

impl ActiveModelBehavior for ActiveModel {}
