use salvo::async_trait;
use sea_orm::DatabaseConnection;

use super::{
    parse_detector_config, parse_rag_analysis_config, parse_soft_vote_config, print_detector_summary,
    print_rag_analysis_summary, print_soft_vote_summary,
};
use crate::services::compliance::anomaly::pipeline::{
    DetectorKind, run_and_save_detector, run_and_save_soft_voting,
};
use crate::services::compliance::anomaly::rag_analysis::run_and_save_rag_analysis;
use crate::tasks::Task;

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
        let det_cfg = parse_detector_config(args)?;
        let mut vote_cfg = parse_soft_vote_config(args)?;

        let iforest = run_and_save_detector(db, DetectorKind::IForest, &det_cfg).await?;
        print_detector_summary(&iforest);

        let lof = run_and_save_detector(db, DetectorKind::Lof, &det_cfg).await?;
        print_detector_summary(&lof);

        let autoencoder = run_and_save_detector(db, DetectorKind::Autoencoder, &det_cfg).await?;
        print_detector_summary(&autoencoder);

        vote_cfg.iforest_run_id = Some(iforest.run_id);
        vote_cfg.lof_run_id = Some(lof.run_id);
        vote_cfg.autoencoder_run_id = Some(autoencoder.run_id);

        let voted = run_and_save_soft_voting(db, &vote_cfg).await?;
        print_soft_vote_summary(&voted);

        if !args.iter().any(|a| a == "--skip-rag") {
            let mut rag_cfg = parse_rag_analysis_config(args)?;
            rag_cfg.soft_vote_run_id = Some(voted.run_id);
            let analyzed = run_and_save_rag_analysis(db, &rag_cfg).await?;
            print_rag_analysis_summary(&analyzed);
        }
        Ok(())
    }
}
