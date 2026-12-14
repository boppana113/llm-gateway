mod config;
mod error;
#[allow(dead_code)]
mod policy;
mod prices;
mod provider;
mod sse;
use anyhow::Context;
use config::Config;
use std::str::FromStr;

#[derive(Debug)]
enum SubCommand {
    Check,
    Cost,
}

impl FromStr for SubCommand {
    type Err = ();
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input {
            "check" => Ok(SubCommand::Check),
            "cost" => Ok(SubCommand::Cost),
            _ => Err(()),
        }
    }
}

fn check_cmd(args: &[String]) -> anyhow::Result<()> {
    if args.len() != 5 || args[1] != "check" {
        eprintln!("usage: llm-gateway check <config.toml> <api-key> <provider>");
        std::process::exit(2);
    }
    let cfg = Config::load(&args[2]).with_context(|| format!("loading {}", args[2]))?;

    match cfg.authorize(&args[3], &args[4]) {
        Ok(key) => {
            let Some(project) = cfg.project_for(key) else {
                eprintln!("500 key #{} points at missing project", key.id);
                std::process::exit(1);
            };
            println!("ok: key #{} -> project {}", key.id, project.name);
        }
        Err(e) => {
            eprintln!("{} {e}", e.status());
            std::process::exit(1);
        }
    };
    Ok(())
}

fn cost_cmd(args: &[String]) -> anyhow::Result<()> {
    if args.len() != 4 || args[1] != "cost" {
        eprintln!("usage: llm-gateway  cost <usage_log.jsonl> <prices.json>");
        std::process::exit(2);
    }
    let text = std::fs::read_to_string(&args[2]).with_context(|| format!("reading {}", args[2]))?;
    let records = prices::read_log(&text)?;
    let prices = prices::load_prices(&args[3])?;
    let scores = prices::daily_totals(&records, &prices);
    let mut rows: Vec<_> = scores.into_iter().collect(); // Vec<(String, f64)>
    rows.sort_by(|a, b| a.0.cmp(&b.0)); // sort by the key
    println!("{:<10} {:<10} {:>9}", "project", "day", "cost");
    for ((project, day), cost) in &rows {
        let money = format!("${:.4}", cost);
        println!("{:<10} {:<10} {:>9}", project, day, money);
    }

    Ok(())
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("usage: llm-gateway <check/cost> ");
        std::process::exit(2);
    }

    match SubCommand::from_str(&args[1]) {
        Ok(SubCommand::Check) => check_cmd(&args),
        Ok(SubCommand::Cost) => cost_cmd(&args),
        _ => {
            eprintln!("Unknown SubCommand given");
            std::process::exit(1);
        }
    }
}
