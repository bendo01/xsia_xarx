use salvo::async_trait;
use sea_orm::DatabaseConnection;

use super::{parse_rag_analysis_config, print_rag_analysis_summary};
use crate::services::compliance::anomaly::rag_analysis::run_and_save_rag_analysis_with_progress;
use crate::tasks::Task;
use crate::tasks::progress::TaskProgress;

pub struct AnalyzeRagTask;

#[async_trait]
impl Task for AnalyzeRagTask {
    fn name(&self) -> &str {
        "compliance:analyze-rag"
    }

    fn description(&self) -> &str {
        "Analyzes saved soft-voting results from compliance.anomaly_soft_votes per (academic_year, entity_type) using hybrid RAG + local LLM and saves descriptive explanations to compliance.anomaly_rag_analyses (--soft-vote-run=<uuid>, --academic-year=2023, --model=qwen|gemma|qwen3|gemma1b, --top-k=3, --max-tokens=512, --temperature=0.2, --samples=5, --include-revoked)"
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
        let cfg = parse_rag_analysis_config(args)?;
        reporter.info(Some("rag"), Some(5), "Preparing RAG analysis from saved soft-voting results...");
        let summary = run_and_save_rag_analysis_with_progress(db, &cfg, |done, total, msg| {
            let pct = if total > 0 { 5 + (done * 90 / total) as u8 } else { 90 };
            reporter.info(Some("rag"), Some(pct), msg.to_owned());
        })
        .await?;
        print_rag_analysis_summary(&summary);
        reporter.complete(
            format!("Saved {} RAG analyses (run {})", summary.items.len(), summary.run_id),
            Some(serde_json::json!({
                "run_id": summary.run_id,
                "soft_vote_run_id": summary.soft_vote_run_id,
                "model": summary.model.id(),
                "analysis_count": summary.items.len(),
            })),
        );
        Ok(())
    }
}
