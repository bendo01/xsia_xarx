use super::{add_audit_cols, drop, ensure_schema, id_col, index, tbl};
use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261222_100001_schema_compliance_table_anomaly_rag_analyses"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        ensure_schema(manager).await?;
        let mut table = Table::create();
        table
            .table(tbl("anomaly_rag_analyses"))
            .if_not_exists()
            .col(id_col())
            .col(ColumnDef::new("run_id").uuid().not_null())
            .col(ColumnDef::new("soft_vote_run_id").uuid().not_null())
            .col(ColumnDef::new("academic_year").string_len(16).not_null())
            .col(ColumnDef::new("entity_type").string_len(16).not_null())
            .col(
                ColumnDef::new("semesters")
                    .json_binary()
                    .not_null()
                    .default(Expr::cust("'[]'::jsonb")),
            )
            .col(ColumnDef::new("total_scored").integer().not_null())
            .col(ColumnDef::new("flagged_count").integer().not_null())
            .col(ColumnDef::new("high_severity_count").integer().not_null())
            .col(ColumnDef::new("medium_severity_count").integer().not_null())
            .col(ColumnDef::new("low_severity_count").integer().not_null())
            .col(
                ColumnDef::new("summary_stats")
                    .json_binary()
                    .not_null()
                    .default(Expr::cust("'{}'::jsonb")),
            )
            .col(ColumnDef::new("retrieval_query").text().not_null())
            .col(
                ColumnDef::new("citations")
                    .json_binary()
                    .not_null()
                    .default(Expr::cust("'[]'::jsonb")),
            )
            .col(ColumnDef::new("explanation").text().not_null())
            .col(ColumnDef::new("llm_model").string_len(128).not_null())
            .col(ColumnDef::new("prompt_tokens").integer())
            .col(ColumnDef::new("new_tokens").integer())
            .col(ColumnDef::new("generation_ms").big_integer());
        add_audit_cols(&mut table);
        table.primary_key(
            Index::create()
                .name("compliance_anomaly_rag_analyses_pkey")
                .col(Alias::new("id")),
        );
        manager.create_table(table.to_owned()).await?;
        index(
            manager,
            "idx_compliance_anomaly_rag_analyses_run_id",
            "anomaly_rag_analyses",
            &["run_id"],
        )
        .await?;
        index(
            manager,
            "idx_compliance_anomaly_rag_analyses_soft_vote_run",
            "anomaly_rag_analyses",
            &["soft_vote_run_id"],
        )
        .await?;
        index(
            manager,
            "idx_compliance_anomaly_rag_analyses_ay_entity",
            "anomaly_rag_analyses",
            &["academic_year", "entity_type"],
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop(manager, "anomaly_rag_analyses").await
    }
}
