use salvo::async_trait;
use sea_orm::DatabaseConnection;

use super::{parse_detector_config, print_detector_summary};
use crate::services::compliance::anomaly::pipeline::{DetectorKind, run_and_save_detector};
use crate::tasks::Task;
use crate::tasks::progress::TaskProgress;

pub struct AnalyzeIForestTask;

#[async_trait]
impl Task for AnalyzeIForestTask {
    fn name(&self) -> &str {
        "compliance:analyze-iforest"
    }

    fn description(&self) -> &str {
        "Runs Isolation Forest anomaly analysis over feeder_master (clustered by academic_year & semester) and saves scores to compliance.anomaly_detector_scores (--academic-year=2023, --seed=42)"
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
        let cfg = parse_detector_config(args)?;
        reporter.info(Some("iforest"), Some(10), "Running Isolation Forest over feeder_master...");
        let summary = run_and_save_detector(db, DetectorKind::IForest, &cfg).await?;
        print_detector_summary(&summary);
        reporter.complete(
            format!("Saved {} Isolation Forest scores (run {})", summary.total_rows, summary.run_id),
            Some(serde_json::json!({
                "run_id": summary.run_id,
                "detector": "iforest",
                "total_rows": summary.total_rows,
            })),
        );
        Ok(())
    }
}
