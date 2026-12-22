pub mod compliance_01_analyze_iforest;
pub mod compliance_02_analyze_lof;
pub mod compliance_03_analyze_autoencoder;
pub mod compliance_04_analyze_soft_voting;
pub mod compliance_05_analyze_pipeline;
pub mod compliance_06_analyze_rag;

use uuid::Uuid;

use crate::services::ai::generation::LlmKind;
use crate::services::compliance::anomaly::pipeline::{
    DetectorConfig, DetectorRunSummary, SoftVoteConfig, SoftVoteRunSummary,
};
use crate::services::compliance::anomaly::rag_analysis::{RagAnalysisConfig, RagAnalysisRunSummary};

pub(crate) fn arg<'a>(args: &'a [String], key: &str) -> Option<&'a str> {
    args.iter().find_map(|a| a.strip_prefix(key))
}

pub(crate) fn parse_detector_config(args: &[String]) -> Result<DetectorConfig, Box<dyn std::error::Error>> {
    let mut cfg = DetectorConfig::default();
    if let Some(v) = arg(args, "--epochs=") {
        cfg.epochs = v.parse().map_err(|_| "--epochs expects a positive integer")?;
    }
    if let Some(v) = arg(args, "--max-train-rows=") {
        cfg.max_train_rows = v.parse().map_err(|_| "--max-train-rows expects a positive integer")?;
    }
    if let Some(v) = arg(args, "--seed=") {
        cfg.seed = v.parse().map_err(|_| "--seed expects an unsigned integer")?;
    }
    if let Some(v) = arg(args, "--academic-year=") {
        let trimmed = v.trim();
        if !trimmed.is_empty() {
            cfg.academic_year = Some(trimmed.to_owned());
        }
    }
    Ok(cfg)
}

pub(crate) fn parse_soft_vote_config(args: &[String]) -> Result<SoftVoteConfig, Box<dyn std::error::Error>> {
    let mut cfg = SoftVoteConfig::default();
    if let Some(w) = arg(args, "--weights=") {
        let parsed: Vec<f64> = w.split(',').filter_map(|v| v.trim().parse().ok()).collect();
        let weights: [f64; 3] = parsed
            .try_into()
            .map_err(|_| "--weights expects three numbers, e.g. --weights=1,1,1")?;
        cfg.weights = weights;
    }
    if let Some(v) = arg(args, "--top=") {
        cfg.top_fraction = v.parse().map_err(|_| "--top expects a decimal fraction, e.g. --top=0.02")?;
    }
    if let Some(v) = arg(args, "--iforest-run=") {
        cfg.iforest_run_id = Some(Uuid::parse_str(v.trim()).map_err(|_| "--iforest-run expects a valid UUID")?);
    }
    if let Some(v) = arg(args, "--lof-run=") {
        cfg.lof_run_id = Some(Uuid::parse_str(v.trim()).map_err(|_| "--lof-run expects a valid UUID")?);
    }
    if let Some(v) = arg(args, "--autoencoder-run=") {
        cfg.autoencoder_run_id = Some(Uuid::parse_str(v.trim()).map_err(|_| "--autoencoder-run expects a valid UUID")?);
    }
    if let Some(v) = arg(args, "--academic-year=") {
        let trimmed = v.trim();
        if !trimmed.is_empty() {
            cfg.academic_year = Some(trimmed.to_owned());
        }
    }
    cfg.sync_events = args.iter().any(|a| a == "--sync-events");
    Ok(cfg)
}

pub(crate) fn parse_rag_analysis_config(args: &[String]) -> Result<RagAnalysisConfig, Box<dyn std::error::Error>> {
    let mut cfg = RagAnalysisConfig::default();
    if let Some(v) = arg(args, "--soft-vote-run=") {
        cfg.soft_vote_run_id = Some(Uuid::parse_str(v.trim()).map_err(|_| "--soft-vote-run expects a valid UUID")?);
    }
    if let Some(v) = arg(args, "--academic-year=") {
        let trimmed = v.trim();
        if !trimmed.is_empty() {
            cfg.academic_year = Some(trimmed.to_owned());
        }
    }
    if let Some(v) = arg(args, "--model=") {
        cfg.model = LlmKind::parse(v).ok_or("--model expects one of: qwen, gemma, qwen3, gemma1b")?;
    }
    if let Some(v) = arg(args, "--top-k=") {
        cfg.top_k = v.parse::<usize>().map_err(|_| "--top-k expects a positive integer")?.clamp(1, 10);
    }
    if let Some(v) = arg(args, "--max-tokens=") {
        cfg.gen_params.max_new_tokens = v.parse::<usize>().map_err(|_| "--max-tokens expects a positive integer")?.clamp(64, 1024);
    }
    if let Some(v) = arg(args, "--temperature=") {
        cfg.gen_params.temperature = v.parse::<f64>().map_err(|_| "--temperature expects a number between 0 and 1")?.clamp(0.0, 1.0);
    }
    if let Some(v) = arg(args, "--samples=") {
        cfg.max_samples = v.parse::<usize>().map_err(|_| "--samples expects a positive integer")?;
    }
    cfg.include_revoked = args.iter().any(|a| a == "--include-revoked");
    Ok(cfg)
}

pub(crate) fn print_rag_analysis_summary(summary: &RagAnalysisRunSummary) {
    println!(
        "==> [RAG Analysis / {}] Saved {} descriptive analyses to compliance.anomaly_rag_analyses (run {}, source soft_vote_run {})",
        summary.model.id(),
        summary.items.len(),
        summary.run_id,
        summary.soft_vote_run_id
    );
    for item in &summary.items {
        println!(
            "  academic_year={} entity={}: {}/{} flagged, {} citations, {} tokens, {} ms",
            item.academic_year,
            item.entity_type,
            item.flagged_count,
            item.total_scored,
            item.citation_count,
            item.new_tokens,
            item.generation_ms
        );
    }
}

pub(crate) fn print_detector_summary(summary: &DetectorRunSummary) {
    println!(
        "==> [{}] Saved {} scores to compliance.anomaly_detector_scores (run {})",
        summary.detector.label(),
        summary.total_rows,
        summary.run_id
    );
    for ((ay, entity_type), count) in &summary.by_academic_year {
        println!("  academic_year={ay} entity={entity_type}: {count} rows");
    }
}

pub(crate) fn print_soft_vote_summary(summary: &SoftVoteRunSummary) {
    println!(
        "==> [Soft Voting] Saved {} votes ({} flagged) to compliance.anomaly_soft_votes (run {})",
        summary.total_rows, summary.flagged_rows, summary.run_id
    );
    println!(
        "  source runs: iforest={:?} lof={:?} autoencoder={:?}",
        summary.iforest_run_id, summary.lof_run_id, summary.autoencoder_run_id
    );
    for ((ay, entity_type), (total, flagged)) in &summary.by_academic_year {
        println!("  academic_year={ay} entity={entity_type}: {total} scored, {flagged} flagged");
    }
    if summary.synced_events > 0 {
        println!("  synced {} flagged rows to compliance.anomaly_events", summary.synced_events);
    }
}
