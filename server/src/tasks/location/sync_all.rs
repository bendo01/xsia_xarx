use salvo::async_trait;
use sea_orm::DatabaseConnection;

use crate::tasks::location::{
    SyncOptions, sync_provinces::SyncProvincesTask, sync_regencies::SyncRegenciesTask,
    sync_sub_districts::SyncSubDistrictsTask, sync_villages::SyncVillagesTask,
};
use crate::tasks::progress::TaskProgress;
use crate::tasks::Task;

pub struct SyncAllTask;

async fn execute(
    db: &DatabaseConnection,
    args: &[String],
    reporter: &TaskProgress,
) -> Result<(), Box<dyn std::error::Error>> {
    let opts = SyncOptions::parse(args);
    let steps: Vec<(&str, Box<dyn Task>, u8)> = vec![
        ("provinces", Box::new(SyncProvincesTask), 25),
        ("regencies", Box::new(SyncRegenciesTask), 50),
        ("sub-districts", Box::new(SyncSubDistrictsTask), 75),
        ("villages", Box::new(SyncVillagesTask), 100),
    ];

    println!(
        "==> Running full location sync{}...",
        if opts.dry_run { " (dry run)" } else { "" }
    );
    if let Some(ref p) = opts.province {
        println!("    Province filter: {p}");
    }

    for (idx, (label, task, end_pct)) in steps.into_iter().enumerate() {
        println!("\n[{}/4] {} ({})", idx + 1, label, task.name());
        let step_reporter = TaskProgress::noop(task.name());
        task.run_with_progress(db, args, &step_reporter).await?;
        reporter.stage_done(label, end_pct, format!("Finished syncing {label}"), None);
    }

    reporter.complete("Full location sync finished", None);
    println!(
        "\n==> Full location sync {}!",
        if opts.dry_run {
            "preview finished (nothing written)"
        } else {
            "completed"
        }
    );
    Ok(())
}

#[async_trait]
impl Task for SyncAllTask {
    fn name(&self) -> &str {
        "location:sync-all"
    }

    fn description(&self) -> &str {
        "Sync provinces, regencies, sub-districts, and villages from nomor.net in order (--dry-run, --province=<name>)"
    }

    async fn run(
        &self,
        db: &DatabaseConnection,
        args: &[String],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let reporter = TaskProgress::noop(self.name());
        execute(db, args, &reporter).await
    }

    async fn run_with_progress(
        &self,
        db: &DatabaseConnection,
        args: &[String],
        reporter: &TaskProgress,
    ) -> Result<(), Box<dyn std::error::Error>> {
        execute(db, args, reporter).await
    }
}
