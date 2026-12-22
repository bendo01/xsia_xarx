use salvo::async_trait;
use sea_orm::DatabaseConnection;

use super::{parse_rag_analysis_config, print_rag_analysis_summary};
use crate::services::compliance::anomaly::rag_analysis::run_and_save_rag_analysis;
use crate::tasks::Task;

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
        let cfg = parse_rag_analysis_config(args)?;
        let summary = run_and_save_rag_analysis(db, &cfg).await?;
        print_rag_analysis_summary(&summary);
        Ok(())
    }
}
