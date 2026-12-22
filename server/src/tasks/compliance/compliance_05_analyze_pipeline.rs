use salvo::async_trait;
use sea_orm::DatabaseConnection;

use super::{
    parse_detector_config, parse_rag_analysis_config, parse_soft_vote_config, print_detector_summary,
    print_rag_analysis_summary, print_soft_vote_summary,
};
use crate::services::compliance::anomaly::pipeline::{
    DetectorKind, run_and_save_detector, run_and_save_soft_voting,
};
use crate::services::compliance::anomaly::rag_analysis::run_and_save_rag_analysis_with_progress;
use crate::tasks::Task;
use crate::tasks::progress::TaskProgress;

pub struct AnalyzePipelineTask;

#[async_trait]
impl Task for AnalyzePipelineTask {
    fn name(&self) -> &str {
        "compliance:analyze-pipeline"
    }

    fn description(&self) -> &str {
        "Runs Isolation Forest, LOF, Dense Autoencoder, Soft Voting, and RAG descriptive analysis in sequence, saving each stage to PostgreSQL (--academic-year=2023, --weights=1,1,1, --top=0.02, --epochs=100, --seed=42, --sync-events, --skip-rag, --model=qwen|gemma|qwen3|gemma1b, --top-k=3, --max-tokens=512)"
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
        let det_cfg = parse_detector_config(args)?;
        let mut vote_cfg = parse_soft_vote_config(args)?;
        let skip_rag = args.iter().any(|a| a == "--skip-rag");

        reporter.info(Some("iforest"), Some(5), "Running Isolation Forest analysis...");
        let iforest = run_and_save_detector(db, DetectorKind::IForest, &det_cfg).await?;
        print_detector_summary(&iforest);
        reporter.stage_done(
            "iforest",
            if skip_rag { 25 } else { 20 },
            format!("Saved {} Isolation Forest scores (run {})", iforest.total_rows, iforest.run_id),
            Some(serde_json::json!({ "run_id": iforest.run_id, "total_rows": iforest.total_rows })),
        );

        reporter.info(Some("lof"), Some(if skip_rag { 30 } else { 25 }), "Running Local Outlier Factor (LOF) analysis...");
        let lof = run_and_save_detector(db, DetectorKind::Lof, &det_cfg).await?;
        print_detector_summary(&lof);
        reporter.stage_done(
            "lof",
            if skip_rag { 50 } else { 40 },
            format!("Saved {} LOF scores (run {})", lof.total_rows, lof.run_id),
            Some(serde_json::json!({ "run_id": lof.run_id, "total_rows": lof.total_rows })),
        );

        reporter.info(
            Some("autoencoder"),
            Some(if skip_rag { 55 } else { 45 }),
            "Training and scoring Dense Autoencoder...",
        );
        let autoencoder = run_and_save_detector(db, DetectorKind::Autoencoder, &det_cfg).await?;
        print_detector_summary(&autoencoder);
        reporter.stage_done(
            "autoencoder",
            if skip_rag { 78 } else { 60 },
            format!("Saved {} Dense Autoencoder scores (run {})", autoencoder.total_rows, autoencoder.run_id),
            Some(serde_json::json!({ "run_id": autoencoder.run_id, "total_rows": autoencoder.total_rows })),
        );

        vote_cfg.iforest_run_id = Some(iforest.run_id);
        vote_cfg.lof_run_id = Some(lof.run_id);
        vote_cfg.autoencoder_run_id = Some(autoencoder.run_id);

        reporter.info(Some("soft_voting"), Some(if skip_rag { 85 } else { 65 }), "Running soft voting from saved scores...");
        let voted = run_and_save_soft_voting(db, &vote_cfg).await?;
        print_soft_vote_summary(&voted);

        let mut rag_run_id = None;
        let mut rag_count = 0usize;
        if !skip_rag {
            reporter.stage_done(
                "soft_voting",
                75,
                format!("Saved {} soft votes ({} flagged, run {})", voted.total_rows, voted.flagged_rows, voted.run_id),
                Some(serde_json::json!({
                    "run_id": voted.run_id,
                    "total_rows": voted.total_rows,
                    "flagged_rows": voted.flagged_rows,
                })),
            );

            let mut rag_cfg = parse_rag_analysis_config(args)?;
            rag_cfg.soft_vote_run_id = Some(voted.run_id);
            let analyzed = run_and_save_rag_analysis_with_progress(db, &rag_cfg, |done, total, msg| {
                let pct = if total > 0 { 75 + (done * 23 / total) as u8 } else { 98 };
                reporter.info(Some("rag"), Some(pct), msg.to_owned());
            })
            .await?;
            print_rag_analysis_summary(&analyzed);
            rag_run_id = Some(analyzed.run_id);
            rag_count = analyzed.items.len();
        }

        reporter.complete(
            "Compliance analysis pipeline completed",
            Some(serde_json::json!({
                "iforest_run_id": iforest.run_id,
                "lof_run_id": lof.run_id,
                "autoencoder_run_id": autoencoder.run_id,
                "soft_vote_run_id": voted.run_id,
                "soft_vote_flagged": voted.flagged_rows,
                "rag_run_id": rag_run_id,
                "rag_analysis_count": rag_count,
            })),
        );
        Ok(())
    }
}
