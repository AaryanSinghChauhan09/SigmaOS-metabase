#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "sigmaos-metabase", about = "SigmaOS Metabase manager")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List }
fn main() { let _cli = Cli::parse(); println!("SigmaOS Metabase: no questions configured."); }
