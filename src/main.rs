//! sigmaos-metabase — SigmaOS question/collection manager CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_metabase::{MetabaseManager, MetabaseQuestion}`.
//! State persists as JSON under `$XDG_STATE_HOME/sigmaos/metabase.json`.

use serde::{Deserialize, Serialize};
use sigmaos_metabase::{MetabaseManager, MetabaseQuestion};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

#[derive(Serialize, Deserialize, Default)]
struct State {
    collections: Vec<String>,
    questions: Vec<MetabaseQuestion>,
}

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/metabase.json")
}

fn load() -> State {
    fs::read_to_string(state_path())
        .ok()
        .and_then(|t| serde_json::from_str::<State>(&t).ok())
        .unwrap_or_default()
}

fn save(s: &State) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn manager(s: &State) -> MetabaseManager {
    let mut m = MetabaseManager::new();
    for c in &s.collections {
        m.add_collection(c);
    }
    for q in &s.questions {
        m.add_question(q.clone()).ok();
    }
    m
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-metabase <command> [args]");
    eprintln!("commands:");
    eprintln!("  collection add <name>");
    eprintln!("  collections");
    eprintln!("  question add <id> <name> <collection> <sql...>");
    eprintln!("  question archive <id>");
    eprintln!("  question restore <id>");
    eprintln!("  list                            active questions");
    eprintln!("  get <id>");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 {
        usage();
    }
    let mut state = load();
    let result: Result<(), String> = (|| {
        match (args[0].as_str(), args[1].as_str()) {
            ("collection", "add") => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-metabase collection add <name>".into());
                }
                if !state.collections.contains(&args[2]) {
                    state.collections.push(args[2].clone());
                }
                save(&state)?;
                println!("collection '{}' added", args[2]);
            }
            ("collections", _) => {
                for c in &state.collections {
                    println!("{c}");
                }
            }
            ("question", "add") => {
                if args.len() < 6 {
                    return Err(
                        "usage: sigmaos-metabase question add <id> <name> <collection> <sql...>"
                            .into(),
                    );
                }
                let id: u32 = args[2].parse().map_err(|_| "invalid id".to_string())?;
                let q = MetabaseQuestion::new(id, &args[3], &args[5..].join(" "), &args[4])
                    .map_err(|e| e.to_string())?;
                manager(&state)
                    .add_question(q.clone())
                    .map_err(|e| e.to_string())?;
                state.questions.retain(|x| x.id != q.id);
                state.questions.push(q);
                save(&state)?;
                println!("question {} added", id);
            }
            ("question", "archive") | ("question", "restore") => {
                if args.len() != 3 {
                    return Err(format!("usage: sigmaos-metabase question {} <id>", args[1]))
                        .into();
                }
                let id: u32 = args[2].parse().map_err(|_| "invalid id".to_string())?;
                let q = state
                    .questions
                    .iter_mut()
                    .find(|q| q.id == id)
                    .ok_or_else(|| format!("question {id} not found"))?;
                if args[1] == "archive" {
                    q.archive();
                } else {
                    q.restore();
                }
                save(&state)?;
                println!("question {id} {}", args[1]);
            }
            ("list", _) => {
                for q in manager(&state).active_questions() {
                    println!("{} [{}] {} — {}", q.id, q.collection, q.name, q.query);
                }
            }
            ("get", _) => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-metabase get <id>".into());
                }
                let id: u32 = args[1].parse().map_err(|_| "invalid id".to_string())?;
                let m = manager(&state);
                let q = m.get_question(id).map_err(|e| e.to_string())?;
                println!("id: {}", q.id);
                println!("name: {}", q.name);
                println!("collection: {}", q.collection);
                println!("archived: {}", q.is_archived);
                println!("query: {}", q.query);
            }
            (other, _) => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-metabase: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
