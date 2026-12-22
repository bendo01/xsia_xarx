use super::{add_audit_cols, drop, ensure_schema, id_col, index, tbl};
use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261219_100002_schema_compliance_table_anomaly_soft_votes"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        ensure_schema(manager).await?;
        let mut table = Table::create();
        table
            .table(tbl("anomaly_soft_votes"))
            .if_not_exists()
            .col(id_col())
            .col(ColumnDef::new("run_id").uuid().not_null())
            .col(ColumnDef::new("iforest_run_id").uuid())
            .col(ColumnDef::new("lof_run_id").uuid())
            .col(ColumnDef::new("autoencoder_run_id").uuid())
            .col(ColumnDef::new("academic_year_id").uuid())
            .col(ColumnDef::new("academic_year").string_len(16).not_null())
            .col(ColumnDef::new("semester").string_len(16).not_null())
            .col(ColumnDef::new("entity_type").string_len(16).not_null())
            .col(ColumnDef::new("entity_id").uuid().not_null())
            .col(ColumnDef::new("iforest_rank").double())
            .col(ColumnDef::new("lof_rank").double())
            .col(ColumnDef::new("autoencoder_rank").double())
            .col(ColumnDef::new("vote_score").double().not_null())
            .col(ColumnDef::new("severity").string_len(16).not_null())
            .col(ColumnDef::new("is_flagged").boolean().not_null().default(false))
            .col(ColumnDef::new("features").json_binary())
            .col(
                ColumnDef::new("weights")
                    .json_binary()
                    .not_null()
                    .default(Expr::cust("'{}'::jsonb")),
            );
        add_audit_cols(&mut table);
        table.primary_key(
            Index::create()
                .name("compliance_anomaly_soft_votes_pkey")
                .col(Alias::new("id")),
        );
        manager.create_table(table.to_owned()).await?;
        index(
            manager,
            "idx_compliance_anomaly_soft_votes_run_id",
            "anomaly_soft_votes",
            &["run_id"],
        )
        .await?;
        index(
            manager,
            "idx_compliance_anomaly_soft_votes_ay_cluster",
            "anomaly_soft_votes",
            &["academic_year", "semester", "entity_type"],
        )
        .await?;
        index(
            manager,
            "idx_compliance_anomaly_soft_votes_ay_id",
            "anomaly_soft_votes",
            &["academic_year_id"],
        )
        .await?;
        index(
            manager,
            "idx_compliance_anomaly_soft_votes_flagged",
            "anomaly_soft_votes",
            &["run_id", "is_flagged"],
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop(manager, "anomaly_soft_votes").await
    }
}
