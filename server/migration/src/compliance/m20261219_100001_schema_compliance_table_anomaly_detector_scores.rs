use super::{add_audit_cols, drop, ensure_schema, id_col, index, tbl};
use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261219_100001_schema_compliance_table_anomaly_detector_scores"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        ensure_schema(manager).await?;
        let mut table = Table::create();
        table
            .table(tbl("anomaly_detector_scores"))
            .if_not_exists()
            .col(id_col())
            .col(ColumnDef::new("run_id").uuid().not_null())
            .col(ColumnDef::new("academic_year_id").uuid())
            .col(ColumnDef::new("academic_year").string_len(16).not_null())
            .col(ColumnDef::new("semester").string_len(16).not_null())
            .col(ColumnDef::new("entity_type").string_len(16).not_null())
            .col(ColumnDef::new("entity_id").uuid().not_null())
            .col(ColumnDef::new("detector").string_len(32).not_null()) // iforest | lof | autoencoder
            .col(ColumnDef::new("raw_score").double().not_null())
            .col(ColumnDef::new("percentile_rank").double().not_null())
            .col(ColumnDef::new("features").json_binary());
        add_audit_cols(&mut table);
        table.primary_key(
            Index::create()
                .name("compliance_anomaly_detector_scores_pkey")
                .col(Alias::new("id")),
        );
        manager.create_table(table.to_owned()).await?;
        index(
            manager,
            "idx_compliance_anomaly_detector_scores_run_id",
            "anomaly_detector_scores",
            &["run_id"],
        )
        .await?;
        index(
            manager,
            "idx_compliance_anomaly_detector_scores_ay_cluster",
            "anomaly_detector_scores",
            &["academic_year", "semester", "entity_type", "detector"],
        )
        .await?;
        index(
            manager,
            "idx_compliance_anomaly_detector_scores_ay_id",
            "anomaly_detector_scores",
            &["academic_year_id"],
        )
        .await?;
        index(
            manager,
            "idx_compliance_anomaly_detector_scores_entity",
            "anomaly_detector_scores",
            &["entity_type", "entity_id", "semester"],
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop(manager, "anomaly_detector_scores").await
    }
}
