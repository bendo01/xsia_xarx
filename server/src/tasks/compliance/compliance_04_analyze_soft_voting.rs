use salvo::async_trait;
use sea_orm::DatabaseConnection;

use super::{parse_soft_vote_config, print_soft_vote_summary};
use crate::services::compliance::anomaly::pipeline::run_and_save_soft_voting;
use crate::tasks::Task;

pub struct AnalyzeSoftVotingTask;

#[async_trait]
impl Task for AnalyzeSoftVotingTask {
    fn name(&self) -> &str {
        "compliance:analyze-soft-voting"
    }

    fn description(&self) -> &str {
        "Consumes saved Isolation Forest, LOF, and Autoencoder scores from compliance.anomaly_detector_scores, runs soft voting per (academic_year, semester), and saves results to compliance.anomaly_soft_votes (--weights=1,1,1, --top=0.02, --academic-year=2023, --iforest-run=<uuid>, --lof-run=<uuid>, --autoencoder-run=<uuid>, --sync-events)"
    }

    async fn run(&self, db: &DatabaseConnection, args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
        let cfg = parse_soft_vote_config(args)?;
        let summary = run_and_save_soft_voting(db, &cfg).await?;
        print_soft_vote_summary(&summary);
        Ok(())
    }
}
