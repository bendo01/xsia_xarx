use indicatif::{ProgressBar, ProgressStyle};
use salvo::async_trait;
use sea_orm::{
    ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait, FromQueryResult, PaginatorTrait, QueryFilter, QueryOrder,
    Statement,
};
use uuid::Uuid;

use crate::jobs::embedding::embed::PdfEmbeddingJob;
use crate::models::ai::chunk;
use crate::models::document::transaction::archives::{self, CHUNKABLE_TYPE};
use crate::services::ai::embedding::EMBEDDING_MODEL;
use crate::services::ai::ingest::ingest_pdf;
use crate::services::ai::{EmbeddingService, docling, knowledge};
use crate::tasks::Task;
use crate::tasks::progress::TaskProgress;

pub struct GenerateKnowledgebaseTask;

#[async_trait]
impl Task for GenerateKnowledgebaseTask {
    fn name(&self) -> &str {
        "compliance:generate-knowledgebase"
    }

    fn description(&self) -> &str {
        "Embeds every archive with is_knowledge = true into ai.chunks (chunkable_type=Archive); --only=TEXT filters by file name, --limit=N stops after N archives, --force re-embeds archives that already have chunks; --reembed only recomputes the vectors of existing chunks with the current embedding model (no docling), e.g. after changing the model"
    }

    async fn run(&self, db: &DatabaseConnection, args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
        self.run_with_progress(db, args, &TaskProgress::noop(self.name())).await
    }

    async fn run_with_progress(
        &self,
        db: &DatabaseConnection,
        args: &[String],
        reporter: &TaskProgress,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let arg = |key: &str| args.iter().find_map(|a| a.strip_prefix(key));
        let only = arg("--only=").map(str::to_lowercase);
        let limit = arg("--limit=").and_then(|n| n.parse::<usize>().ok());
        let force = args.iter().any(|a| a == "--force");

        if args.iter().any(|a| a == "--reembed") {
            return reembed_chunks(db, reporter).await;
        }

        if !docling::is_available().await {
            return Err(knowledge::DOCLING_MISSING_WARNING.into());
        }

        let mut rows = archives::Entity::find()
            .filter(archives::Column::IsKnowledge.eq(true))
            .filter(archives::Column::DeletedAt.is_null())
            .order_by_asc(archives::Column::Name)
            .all(db)
            .await?;
        if let Some(only) = &only {
            rows.retain(|a| a.name.to_lowercase().contains(only));
        }
        if let Some(limit) = limit {
            rows.truncate(limit);
        }
        let total = rows.len();
        println!("==> {total} knowledge archive(s)");
        reporter.info(Some("scan"), Some(0), format!("Found {total} knowledge archive(s)"));

        let pb = ProgressBar::new(total as u64);
        pb.set_style(
            ProgressStyle::with_template("{bar:40.cyan/blue} {pos}/{len} [{elapsed_precise}<{eta_precise}] {msg}")
                .unwrap()
                .progress_chars("=>-"),
        );

        let (mut done, mut skipped, mut failed) = (0, 0, 0);
        for (i, archive) in rows.iter().enumerate() {
            let pct_start = ((i * 100) / total.max(1)).min(99) as u8;
            let pct_end = (((i + 1) * 100) / total.max(1)).min(99) as u8;
            pb.set_message(archive.name.clone());
            reporter.info(Some("embed"), Some(pct_start), format!("[{}/{}] {}", i + 1, total, archive.name));
            match embed_archive(db, archive, force, &pb).await {
                Ok(true) => {
                    done += 1;
                    reporter.stage_done(
                        "embed",
                        pct_end,
                        format!("[{}/{}] {} embedded", i + 1, total, archive.name),
                        Some(serde_json::json!({ "archive": archive.name, "status": "embedded", "done": done, "skipped": skipped, "failed": failed })),
                    );
                }
                Ok(false) => {
                    skipped += 1;
                    reporter.stage_done(
                        "embed",
                        pct_end,
                        format!("[{}/{}] {} skipped", i + 1, total, archive.name),
                        Some(serde_json::json!({ "archive": archive.name, "status": "skipped", "done": done, "skipped": skipped, "failed": failed })),
                    );
                }
                Err(e) => {
                    pb.println(format!("{}: FAILED: {e:#}", archive.name));
                    failed += 1;
                    reporter.stage_done(
                        "embed",
                        pct_end,
                        format!("[{}/{}] {} failed: {e:#}", i + 1, total, archive.name),
                        Some(serde_json::json!({ "archive": archive.name, "status": "failed", "done": done, "skipped": skipped, "failed": failed })),
                    );
                }
            }
            pb.inc(1);
        }
        pb.finish_and_clear();
        println!("==> embedded {done}, skipped {skipped}, failed {failed}");
        reporter.complete(
            format!("Embedded {done}, skipped {skipped}, failed {failed}"),
            Some(serde_json::json!({ "done": done, "skipped": skipped, "failed": failed })),
        );
        Ok(())
    }
}

/// Embeds one archive; `Ok(false)` when it was skipped
async fn embed_archive(
    db: &DatabaseConnection,
    archive: &archives::Model,
    force: bool,
    pb: &ProgressBar,
) -> Result<bool, Box<dyn std::error::Error>> {
    if archive.mimetype != "application/pdf" {
        pb.println(format!("{}: not a PDF ({}), skipped", archive.name, archive.mimetype));
        return Ok(false);
    }
    let path = knowledge::archive_path(archive);
    if !path.is_file() {
        return Err(format!("file not found: {}", path.display()).into());
    }
    let existing = chunk::Entity::find()
        .filter(chunk::Column::ChunkableType.eq(CHUNKABLE_TYPE))
        .filter(chunk::Column::ChunkableId.eq(archive.id))
        .filter(chunk::Column::DeletedAt.is_null())
        .count(db)
        .await?;
    if existing > 0 && !force {
        pb.println(format!("{}: already embedded ({existing} chunks), skipped", archive.name));
        return Ok(false);
    }
    let job = PdfEmbeddingJob {
        pdf_path: path.to_string_lossy().into_owned(),
        file_name: archive.name.clone(),
        file_size: archive.size.unwrap_or_default().max(0) as u64,
        chunkable_type: CHUNKABLE_TYPE.to_owned(),
        chunkable_id: archive.id,
        user_id: None,
        markdown_path: Some(knowledge::markdown_path(archive).to_string_lossy().into_owned()),
    };
    let n = ingest_pdf(db, &job).await?;
    pb.println(format!("{}: {n} chunks", archive.name));
    Ok(true)
}

/// Chunks re-embedded per database round trip
const REEMBED_BATCH: i64 = 64;

#[derive(FromQueryResult)]
struct StaleChunk {
    id: Uuid,
    content: String,
}

/// Recomputes the vector of every chunk that has none, or that was embedded by another model, from the
/// stored `content`. Needs no PDF, so it is much faster than `--force`, and it can be stopped and resumed.
async fn reembed_chunks(db: &DatabaseConnection, reporter: &TaskProgress) -> Result<(), Box<dyn std::error::Error>> {
    let backend = db.get_database_backend();
    let stale = "deleted_at IS NULL AND (embedding IS NULL OR metadata->>'embedding_model' IS DISTINCT FROM $1)";

    #[derive(FromQueryResult)]
    struct Total {
        n: i64,
    }
    let total = Total::find_by_statement(Statement::from_sql_and_values(
        backend,
        format!("SELECT count(*) AS n FROM ai.chunks WHERE {stale}"),
        [EMBEDDING_MODEL.into()],
    ))
    .one(db)
    .await?
    .map_or(0, |t| t.n);
    println!("==> {total} chunk(s) to embed with {EMBEDDING_MODEL}");
    reporter.info(Some("reembed"), Some(0), format!("{total} chunk(s) to re-embed with {EMBEDDING_MODEL}"));

    let pb = ProgressBar::new(total as u64);
    pb.set_style(
        ProgressStyle::with_template("{bar:40.cyan/blue} {pos}/{len} [{elapsed_precise}<{eta_precise}]")
            .unwrap()
            .progress_chars("=>-"),
    );

    let mut processed = 0i64;
    loop {
        let batch = StaleChunk::find_by_statement(Statement::from_sql_and_values(
            backend,
            format!("SELECT id, content FROM ai.chunks WHERE {stale} ORDER BY id LIMIT {REEMBED_BATCH}"),
            [EMBEDDING_MODEL.into()],
        ))
        .all(db)
        .await?;
        if batch.is_empty() {
            break;
        }

        let texts: Vec<String> = batch.iter().map(|c| c.content.clone()).collect();
        let vectors = tokio::task::spawn_blocking(move || EmbeddingService::global()?.embed_passages(&texts)).await??;

        for (chunk, vector) in batch.iter().zip(vectors) {
            let parts: Vec<String> = vector.iter().map(f32::to_string).collect();
            db.execute_raw(Statement::from_sql_and_values(
                backend,
                "UPDATE ai.chunks SET embedding = $1::vector, \
                 metadata = jsonb_set(coalesce(metadata, '{}'::jsonb), '{embedding_model}', to_jsonb($2::text)) \
                 WHERE id = $3"
                    .to_owned(),
                [format!("[{}]", parts.join(",")).into(), EMBEDDING_MODEL.into(), chunk.id.into()],
            ))
            .await?;
        }
        pb.inc(batch.len() as u64);
        processed += batch.len() as i64;
        let pct = if total > 0 { ((processed * 100) / total).min(99) as u8 } else { 99 };
        reporter.info(Some("reembed"), Some(pct), format!("Re-embedded {processed}/{total} chunks"));
    }
    pb.finish_and_clear();
    println!("==> done");
    reporter.complete(
        format!("Re-embedded {processed} chunk(s)"),
        Some(serde_json::json!({ "processed": processed, "total": total })),
    );
    Ok(())
}
