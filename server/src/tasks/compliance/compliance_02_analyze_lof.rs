use salvo::async_trait;
use sea_orm::DatabaseConnection;

use super::{parse_detector_config, print_detector_summary};
use crate::services::compliance::anomaly::pipeline::{DetectorKind, run_and_save_detector};
use crate::tasks::Task;

pub struct AnalyzeLofTask;

#[async_trait]
impl Task for AnalyzeLofTask {
    fn name(&self) -> &str {
        "compliance:analyze-lof"
    }

    fn description(&self) -> &str {
        "Runs Local Outlier Factor (LOF) anomaly analysis over feeder_master (clustered by academic_year & semester) and saves scores to compliance.anomaly_detector_scores (--academic-year=2023)"
    }

    async fn run(&self, db: &DatabaseConnection, args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
        let cfg = parse_detector_config(args)?;
        let summary = run_and_save_detector(db, DetectorKind::Lof, &cfg).await?;
        print_detector_summary(&summary);
        Ok(())
    }
}
