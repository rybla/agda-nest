mod default_package;

use anyhow::Result;
use clap::{ArgAction, Parser, Subcommand};
use std::{env, fs, path::Path, process::Command};

const NEST_HOME: &str = "~/.agda/nest/";

#[derive(Parser, Debug)]
#[command(name = "nest")]
#[command(about = "nest: Agda's package manager")]
#[command(version)]
#[command(propagate_version = true)]
#[command(arg_required_else_help = true)]
struct Cli {
    #[arg(short, long, action = ArgAction::Count, help = "Use verbose output")]
    verbose: u8,

    #[arg(short, long, help = "Do not print nest log messages")]
    quiet: bool,

    #[arg(
        short,
        long,
        help = "Path to nest configuration file. By default, looks for nest.json"
    )]
    config: Option<String>,

    #[command(subcommand)]
    command: Option<Commands>,
}

impl Cli {
    pub fn to_config(&self) -> Config {
        Config {
            verbose: self.verbose,
            quiet: self.quiet,
        }
    }
}

#[derive(serde::Deserialize, serde::Serialize)]
struct Config {
    verbose: u8,
    quiet: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    #[command(alias = "b", about = "Compile this package")]
    Build,
    #[command(
        alias = "c",
        about = "Analyze this package and report errors, but don't build anything"
    )]
    Check,
    #[command(about = "Remove the target directory")]
    Clean,
    #[command(
        alias = "d",
        about = "Build this package's and its dependencies' documentation"
    )]
    Doc,
    #[command(about = "Create a new package")]
    New {
        #[arg(help = "The name of the new package")]
        name: String,
    },
    #[command(about = "Create a new package in an existing directory")]
    Init {
        #[arg(help = "The name of the new package")]
        name: String,
    },
    #[command(about = "Add a dependencies for this package")]
    Add,
    #[command(about = "Remove dependencies from this package")]
    Remove,
    #[command(alias = "r", about = "Run the main function of this package")]
    Run,
    #[command(alias = "t", about = "Run the tests of this package")]
    Test,
    #[command(about = "Run the benchmarks of this package")]
    Bench,
    #[command(about = "Update dependencies of this package")]
    Update,
    #[command(about = "Search registry for packages.")]
    Search,
    #[command(about = "Package and upload this package to the registry")]
    Publish,
    #[command(about = "Install this package")]
    Install,
    #[command(about = "Uninstall this package")]
    Uninstall,
}

fn main() {
    main_impl().unwrap_or_else(|e| println!("{e}"));
}

fn main_impl() -> Result<()> {
    let cli = Cli::parse();

    if !has_nix()? {
        println!(
            "Nix not found. Please install Nix before proceeding. For installation instructions, visit https://nixos.org/download/"
        );
        return Ok(());
    }

    let config = {
        let config_filepath = cli.config.clone().unwrap_or_else(|| "nest.json".to_owned());
        let config_str = fs::read_to_string(config_filepath)?;
        let config_normal: Config = serde_json::from_str(&config_str)?;
        let config_normal = serde_json::to_value(config_normal)?;
        let config = cli.to_config();
        let mut config = serde_json::to_value(config)?;
        json_merge(&mut config, &config_normal);
        anyhow::Ok(config)
    };

    match cli.command {
        Some(Commands::Build) => {
            unimplemented!();
        }
        Some(Commands::Check) => {
            unimplemented!();
        }
        Some(Commands::Clean) => {
            unimplemented!();
        }
        Some(Commands::Doc) => {
            unimplemented!();
        }
        Some(Commands::New { name }) => {
            println!("Creating new package, \"{name}\", in a new directory");

            let package_dir = format!("./{name}");
            let package_dir = Path::new(&package_dir);
            if !package_dir.exists() {
                fs::create_dir_all(package_dir)?;
            }
            env::set_current_dir(package_dir)?;

            default_package::init_package(&name)?;

            Ok(())
        }
        Some(Commands::Init { name }) => {
            println!("Initializing new package, \"{name}\", in the current directory");

            default_package::init_package(&name)?;

            Ok(())
        }
        Some(Commands::Add) => {
            unimplemented!();
        }
        Some(Commands::Remove) => {
            unimplemented!();
        }
        Some(Commands::Run) => {
            unimplemented!();
        }
        Some(Commands::Test) => {
            unimplemented!();
        }
        Some(Commands::Bench) => {
            unimplemented!();
        }
        Some(Commands::Update) => {
            unimplemented!();
        }
        Some(Commands::Search) => {
            unimplemented!();
        }
        Some(Commands::Publish) => {
            unimplemented!();
        }
        Some(Commands::Install) => {
            unimplemented!();
        }
        Some(Commands::Uninstall) => {
            unimplemented!();
        }
        None => Ok(()),
    }
}

fn has_nix() -> Result<bool> {
    let output = Command::new("which").arg("nix").output()?;
    Ok(output.status.success())
}

/// Recursive helper to merge two JSON values.
/// Strategy:
/// - If `cli` is "empty/default" (0, false, null), replace it with `config`.
/// - If both are Objects, recurse into their fields.
fn json_merge(v1: &mut serde_json::Value, v2: &serde_json::Value) {
    use serde_json::Value;

    match (v1, v2) {
        (Value::Object(o1), Value::Object(o2)) => {
            for (k, v) in o2 {
                // If CLI is missing the key, insert from config.
                // If CLI has the key, recurse to check if value is default.
                json_merge(o1.entry(k).or_insert(Value::Null), v);
            }
        }
        (v1, v2) => {
            // If the CLI value is a "default" (unset) value, take the config value.
            if is_default_value(v1) && !is_default_value(v2) {
                *v1 = v2.clone();
            }
        }
    }
}

/// Determines if a JSON value represents a "default" state (not explicitly set by user).
/// Note: clap defaults `u8` to 0 and `bool` to false.
fn is_default_value(v: &serde_json::Value) -> bool {
    use serde_json::Value;

    match v {
        Value::Null => true,
        Value::Bool(b) => !*b, // false is considered default
        Value::Number(n) => {
            // 0 is considered default
            n.as_i64() == Some(0) || n.as_u64() == Some(0) || n.as_f64() == Some(0.0)
        }
        _ => false,
    }
}
