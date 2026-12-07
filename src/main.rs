//! SigmaOS-app-store2 — app catalog CLI.
//!
//! Commands (catalog at --data-dir or $APPSTORE_DATA or /var/lib/sigmaos):
//!   add <id> <name> <version> <category> [description...]
//!   list [--installed] [--category C]
//!   search <query>
//!   install <id> | uninstall <id>
//!   info <id>

use app_store2::{AppEntry, AppManager, AppStoreConfig, InstallManager, SearchManager};
use std::process::ExitCode;

fn data_dir_arg(args: &[String]) -> String {
    if let Some(i) = args.iter().position(|a| a == "--data-dir") {
        if let Some(v) = args.get(i + 1) {
            return v.clone();
        }
    }
    std::env::var("APPSTORE_DATA").unwrap_or_else(|_| "/var/lib/sigmaos".into())
}

fn manager(args: &[String]) -> anyhow::Result<AppManager> {
    let mut cfg = AppStoreConfig::load_default()?;
    cfg.data_dir = data_dir_arg(args);
    AppManager::new(cfg)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: app-store2 add|list|search|install|uninstall|info ... [--data-dir DIR]");
        return ExitCode::from(2);
    }
    let cmd = args[0].as_str();
    let positional: Vec<&String> = args[1..]
        .iter()
        .filter(|a| a.as_str() != "--data-dir" && !a.starts_with("--"))
        .collect();
    // rebuild filtered positional properly (flags may take values)
    let mut pos: Vec<String> = Vec::new();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--data-dir" {
            i += 2;
            continue;
        }
        if args[i].starts_with("--") {
            i += 1;
            continue;
        }
        pos.push(args[i].clone());
        i += 1;
    }
    let _ = positional;
    let run = || -> anyhow::Result<i32> {
        let mut apps = manager(&args)?;
        match cmd {
            "add" => {
                if pos.len() < 4 {
                    anyhow::bail!("usage: add <id> <name> <version> <category> [description...]");
                }
                let entry = AppEntry {
                    id: pos[0].clone(),
                    name: pos[1].clone(),
                    version: pos[2].clone(),
                    category: pos[3].clone(),
                    description: pos[4..].join(" "),
                    installed: false,
                };
                apps.register(entry)?;
                println!("added {}", pos[0]);
            }
            "list" => {
                let mut rows: Vec<&AppEntry> = apps.all().iter().collect();
                if args.iter().any(|a| a == "--installed") {
                    rows = apps.installed();
                }
                if let Some(ci) = args.iter().position(|a| a == "--category") {
                    if let Some(c) = args.get(ci + 1) {
                        rows.retain(|a| a.category == *c);
                    }
                }
                for a in &rows {
                    println!(
                        "{} [{}] {} {} {}",
                        a.id,
                        a.category,
                        a.version,
                        if a.installed {
                            "installed"
                        } else {
                            "available"
                        },
                        a.name
                    );
                }
                println!("total={}", rows.len());
            }
            "search" => {
                let q = pos.first().map(String::as_str).unwrap_or("");
                let cfg = AppStoreConfig {
                    data_dir: data_dir_arg(&args),
                    ..Default::default()
                };
                let sm = SearchManager::new(cfg)?;
                let hits = sm.search(apps.all(), q);
                for h in hits {
                    println!(
                        "{:>4} {} [{}] {}",
                        h.score, h.app.id, h.app.category, h.app.name
                    );
                }
            }
            "install" | "uninstall" => {
                let Some(id) = pos.first() else {
                    anyhow::bail!("usage: {cmd} <id>");
                };
                let cfg = AppStoreConfig {
                    data_dir: data_dir_arg(&args),
                    ..Default::default()
                };
                let im = InstallManager::new(cfg)?;
                if cmd == "install" {
                    im.install(&mut apps, id)?;
                } else {
                    im.uninstall(&mut apps, id)?;
                }
                println!("{cmd} {id}");
            }
            "info" => {
                let Some(id) = pos.first() else {
                    anyhow::bail!("usage: info <id>");
                };
                match apps.get(id) {
                    Some(a) => println!(
                        "id={} name={} version={} category={} installed={}\n{}",
                        a.id, a.name, a.version, a.category, a.installed, a.description
                    ),
                    None => anyhow::bail!("unknown app: {id}"),
                }
            }
            _ => anyhow::bail!("unknown command: {cmd}"),
        }
        Ok(0)
    };
    match run() {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
