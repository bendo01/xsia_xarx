use salvo::async_trait;
use sea_orm::DatabaseConnection;

use super::{parse_soft_vote_config, print_soft_vote_summary};
use crate::services::compliance::anomaly::pipeline::run_and_save_soft_voting;
use crate::tasks::Task;
use crate::tasks::progress::TaskProgress;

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
        self.run_with_progress(db, args, &TaskProgress::noop(self.name())).await
    }

    async fn run_with_progress(
        &self,
        db: &DatabaseConnection,
        args: &[String],
        reporter: &TaskProgress,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let cfg = parse_soft_vote_config(args)?;
        reporter.info(Some("soft_voting"), Some(15), "Computing soft voting from saved detector scores...");
        let summary = run_and_save_soft_voting(db, &cfg).await?;
        print_soft_vote_summary(&summary);
        reporter.complete(
            format!("Saved {} soft votes ({} flagged, run {})", summary.total_rows, summary.flagged_rows, summary.run_id),
            Some(serde_json::json!({
                "run_id": summary.run_id,
                "total_rows": summary.total_rows,
                "flagged_rows": summary.flagged_rows,
                "synced_events": summary.synced_events,
                "iforest_run_id": summary.iforest_run_id,
                "lof_run_id": summary.lof_run_id,
                "autoencoder_run_id": summary.autoencoder_run_id,
            })),
        );
        Ok(())
    }
}
