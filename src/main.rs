mod config;
mod error;
mod prices;
#[allow(dead_code)]
mod sse;
use anyhow::Context;
use config::Config;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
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
