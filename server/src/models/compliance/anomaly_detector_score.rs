use sea_orm::entity::prelude::*;

/// Per-entity anomaly score produced by one ML detector (iforest, lof, or autoencoder),
/// clustered by academic year and semester.
#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(schema_name = "compliance", table_name = "anomaly_detector_scores")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub run_id: Uuid,
    pub academic_year_id: Option<Uuid>,
    pub academic_year: String,
    pub semester: String,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub detector: String,
    pub raw_score: f64,
    pub percentile_rank: f64,
    pub features: Option<Json>,
    pub created_at: Option<DateTime>,
    pub updated_at: Option<DateTime>,
    pub deleted_at: Option<DateTime>,
    pub sync_at: Option<DateTime>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
}

impl ActiveModelBehavior for ActiveModel {}
