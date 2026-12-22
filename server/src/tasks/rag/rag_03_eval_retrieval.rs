use salvo::async_trait;
use sea_orm::DatabaseConnection;

use crate::services::compliance::rag::eval::{self, GOLD};
use crate::services::compliance::rag::retrieve::{self, Options};
use crate::tasks::Task;
use crate::tasks::progress::TaskProgress;

pub struct EvalRetrievalTask;

#[async_trait]
impl Task for EvalRetrievalTask {
    fn name(&self) -> &str {
        "compliance:eval-retrieval"
    }

    fn description(&self) -> &str {
        "Scores retrieval on the built-in gold questions: plain RRF vs reranked (hit@1/3/5, MRR); --verbose lists each question"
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
        let verbose = args.iter().any(|a| a == "--verbose");
        let total_steps = (GOLD.len() * 2).max(1);
        let mut completed_steps = 0usize;
        let mut results = Vec::new();
        reporter.info(Some("eval"), Some(0), format!("Evaluating {} gold question(s) (RRF vs rerank)", GOLD.len()));

        for rerank in [false, true] {
            let mode = if rerank { "rerank" } else { "rrf" };
            let mut ranks = Vec::new();
            for (idx, g) in GOLD.iter().enumerate() {
                let hits = retrieve::search(db, g.question, Options { top_k: 10, rerank, ..Options::default() }).await?;
                let rank = eval::first_relevant_rank(&hits, g);
                if verbose {
                    println!("{} rank={rank:?}  {}", if rerank { "rerank" } else { "rrf   " }, g.question);
                }
                ranks.push(rank);
                completed_steps += 1;
                let pct = ((completed_steps * 100) / total_steps).min(99) as u8;
                reporter.info(
                    Some(mode),
                    Some(pct),
                    format!("[{mode} {}/{}] rank={rank:?}", idx + 1, GOLD.len()),
                );
            }
            results.push((mode, eval::summarize(&ranks)));
        }
        println!("\n{} questions", GOLD.len());
        println!("{:<8} {:>6} {:>6} {:>6} {:>6}", "", "hit@1", "hit@3", "hit@5", "MRR");
        let mut payload = serde_json::Map::new();
        for (name, s) in results {
            println!("{name:<8} {:>6.2} {:>6.2} {:>6.2} {:>6.3}", s.hit_at_1, s.hit_at_3, s.hit_at_5, s.mrr);
            payload.insert(
                name.to_owned(),
                serde_json::json!({
                    "hit_at_1": s.hit_at_1,
                    "hit_at_3": s.hit_at_3,
                    "hit_at_5": s.hit_at_5,
                    "mrr": s.mrr,
                }),
            );
        }
        reporter.complete(
            format!("Evaluated {} gold question(s)", GOLD.len()),
            Some(serde_json::json!({ "questions": GOLD.len(), "metrics": payload })),
        );
        Ok(())
    }
}
