use salvo::async_trait;
use sea_orm::DatabaseConnection;

use super::{parse_detector_config, print_detector_summary};
use crate::services::compliance::anomaly::pipeline::{DetectorKind, run_and_save_detector};
use crate::tasks::Task;
use crate::tasks::progress::TaskProgress;

pub struct AnalyzeAutoencoderTask;

#[async_trait]
impl Task for AnalyzeAutoencoderTask {
    fn name(&self) -> &str {
        "compliance:analyze-autoencoder"
    }

    fn description(&self) -> &str {
        "Runs Dense Autoencoder anomaly analysis over feeder_master (clustered by academic_year & semester) and saves scores to compliance.anomaly_detector_scores (--academic-year=2023, --epochs=100, --max-train-rows=5000, --seed=42)"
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
        reporter.info(Some("autoencoder"), Some(10), "Training and scoring Dense Autoencoder over feeder_master...");
        let summary = run_and_save_detector(db, DetectorKind::Autoencoder, &cfg).await?;
        print_detector_summary(&summary);
        reporter.complete(
            format!("Saved {} Dense Autoencoder scores (run {})", summary.total_rows, summary.run_id),
            Some(serde_json::json!({
                "run_id": summary.run_id,
                "detector": "autoencoder",
                "total_rows": summary.total_rows,
            })),
        );
        Ok(())
    }
}
