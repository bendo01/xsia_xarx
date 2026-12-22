use chrono::Utc;
use salvo::async_trait;
use sea_orm::DatabaseConnection;
use std::collections::BTreeMap;

use crate::services::compliance::anomaly::{self, EnsembleConfig, Inputs, loaders, rules::RuleConfig};
use crate::services::compliance::rag::evidence;
use crate::tasks::Task;
use crate::tasks::progress::TaskProgress;

pub struct DetectComplianceAnomaliesTask;

#[async_trait]
impl Task for DetectComplianceAnomaliesTask {
    fn name(&self) -> &str {
        "compliance:detect-anomalies"
    }

    fn description(&self) -> &str {
        "Runs rule + per-semester soft-voting (Isolation Forest, LOF, autoencoder) anomaly detection over feeder_master and prints a report (read-only unless --save, which stores the detections in compliance.anomaly_events under a new experiment run and indexes them in ai.chunks for the chatbot (--no-embed skips the indexing); --top=0.02 sets the ML flag fraction per semester, --weights=1,1,1 the iforest,lof,autoencoder vote weights, --epochs=100 the autoencoder epochs, --samples=5 the rows shown per group, --cite adds the governing regulation text per rule)"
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
        let arg = |key: &str| args.iter().find_map(|a| a.strip_prefix(key));
        let top: f64 = arg("--top=").and_then(|v| v.parse().ok()).unwrap_or(0.02);
        let mut cfg = EnsembleConfig::default();
        if let Some(w) = arg("--weights=") {
            let parsed: Vec<f64> = w.split(',').filter_map(|v| v.trim().parse().ok()).collect();
            let weights: [f64; 3] = parsed.try_into().map_err(|_| "--weights expects three numbers, e.g. --weights=1,1,1")?;
            cfg.weights = weights;
        }
        if let Some(e) = arg("--epochs=").and_then(|v| v.parse().ok()) {
            cfg.epochs = e;
        }
        let samples: usize = arg("--samples=").and_then(|v| v.parse().ok()).unwrap_or(5);

        reporter.info(Some("load"), Some(10), "Loading feeder_master inputs...");
        let inputs = Inputs {
            loads: loaders::lecturer_loads(db).await?,
            classes: loaders::class_enrolments(db).await?,
            students: loaders::student_spans(db, Utc::now().date_naive()).await?,
            student_terms: loaders::student_terms(db).await?,
        };
        println!(
            "==> Loaded {} lecturer-semester loads, {} classes, {} students, {} student-semester records",
            inputs.loads.len(),
            inputs.classes.len(),
            inputs.students.len(),
            inputs.student_terms.len()
        );
        reporter.info(Some("detect"), Some(30), "Running rules + soft-voting anomaly detection...");

        let detections = anomaly::detect(&inputs, &RuleConfig::default(), &cfg, top, 42);

        let mut groups: BTreeMap<(String, String), Vec<&anomaly::Detection>> = BTreeMap::new();
        for d in &detections {
            let key = d.rule_code.map_or_else(|| d.detector.to_owned(), str::to_owned);
            groups.entry((d.entity_type.to_owned(), key)).or_default().push(d);
        }
        println!("==> {} detections", detections.len());
        for ((entity, key), items) in &groups {
            println!("\n{entity} / {key}: {}", items.len());
            for d in items.iter().take(samples) {
                println!("  {} score={:.3} {} {}", d.entity_id, d.score, d.severity.as_str(), d.evidence);
            }
        }
        let mut saved_run_id = None;
        let mut saved_count = 0usize;
        if args.iter().any(|a| a == "--save") {
            reporter.info(Some("save"), Some(65), format!("Saving {} detection(s)...", detections.len()));
            let (run_id, saved) = anomaly::store::save(db, &detections, &cfg, top, 42, !args.iter().any(|a| a == "--no-embed")).await?;
            println!("\n==> Saved {saved} anomalies to compliance.anomaly_events (run {run_id})");
            saved_run_id = Some(run_id);
            saved_count = saved;
        }
        if args.iter().any(|a| a == "--cite") {
            reporter.info(Some("cite"), Some(88), "Looking up governing regulations...");
            println!("\n==> Governing regulations");
            let mut seen = std::collections::HashSet::new();
            for d in detections.iter().filter(|d| d.rule_code.is_some_and(|c| seen.insert(c))) {
                println!("\n{}:", d.rule_code.unwrap_or_default());
                let hits = evidence::regulation_for(db, d, 3).await?;
                if hits.is_empty() {
                    println!("  (no regulation found)");
                }
                for h in hits {
                    let text: String = h.body().split_whitespace().collect::<Vec<_>>().join(" ").chars().take(200).collect();
                    println!("  - {}: {text}", h.citation());
                }
            }
        }
        reporter.complete(
            format!("Detected {} anomaly event(s)", detections.len()),
            Some(serde_json::json!({
                "detections": detections.len(),
                "saved": saved_count,
                "run_id": saved_run_id,
            })),
        );
        Ok(())
    }
}
