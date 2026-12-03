mod config;
mod error;
mod sse;
use anyhow::Context;
use config::Config;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 4 || args[1] != "check" {
        eprintln!("usage: llm-gateway check <config.toml> <api-key>");
        std::process::exit(2);
    }

    let cfg = Config::load(&args[2]).with_context(|| format!("loading {}", args[2]))?;

    let Some(key) = cfg.find_key(&args[3]) else {
        println!("unknown key");
        return Ok(());
    };

    let Some(project) = cfg.project_for(key) else {
        println!("key #{} points at a missing project", key.id);
        return Ok(());
    };

    println!(
        "key #{} -> project {:?}, providers: {:?}",
        key.id, project.name, key.providers
    );
    Ok(())
}
