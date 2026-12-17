use crate::Reported;
use anyhow::Result;
use clap::Args;
use serde_json::json;
use std::path::PathBuf;

#[derive(Args)]
pub(super) struct Options {
    /// JSON files from the same named rnkit test scenario, in display order.
    #[arg(required = true, num_args = 2.., value_name = "REPORT")]
    reports: Vec<PathBuf>,
    /// Fail if the largest observed difference exceeds this many logical units.
    #[arg(long, value_name = "LENGTH")]
    max_spread: Option<f64>,
    /// Require at least one measurement report from each of the five platforms.
    #[arg(long)]
    require_all: bool,
    /// Print a comparison table as a single JSON object.
    #[arg(long)]
    json: bool,
}

impl Options {
    pub(super) fn execute(self) -> Result<()> {
        let result =
            rnkit_ui_test::compare_layout(&self.reports, self.max_spread, self.require_all);
        let summary = match result {
            Ok(report) => report,
            Err(e) if self.json => {
                println!(
                    "{}",
                    json!({"schema":1,"ok":false,"code":"LAYOUT_REPORT","message":e.to_string()})
                );
                return Err(Reported.into());
            }
            Err(e) => return Err(e),
        };
        if self.json {
            println!("{}", serde_json::to_string(&summary)?);
        } else {
            print!("{summary}");
        }
        if summary.ok {
            Ok(())
        } else {
            Err(Reported.into())
        }
    }
}
