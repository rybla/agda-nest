use std::{env, fs, io, path::Path};

use anyhow::Result;
use clap::{ArgAction, Parser, Subcommand};

#[derive(Parser)]
#[command(name = "agda-nest")]
#[command(about = "Agda's package manager")]
#[command(version)]
#[command(propagate_version = true)]
#[command(arg_required_else_help = true)]
struct Cli {
    #[arg(long, help = "List installed commands")]
    list: bool,

    #[arg(short, long, action = ArgAction::Count, help = "Use verbose output")]
    verbose: u8,

    #[arg(short, long, help = "Do not print agda-nest log messages")]
    quiet: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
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
    Init,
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

    if cli.list {
        unimplemented!();
    }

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
            println!("Creating new package: \"{name}\"");

            let package_dir = format!("./{name}");
            let package_dir = Path::new(&package_dir);
            if !package_dir.exists() {
                fs::create_dir_all(package_dir)?;
            }
            env::set_current_dir(package_dir)?;

            init_package(&name)?;

            Ok(())
        }
        Some(Commands::Init) => {
            let current_dir = env::current_dir()?;
            let name = current_dir.to_str().ok_or(io::Error::other(
                "Failed to convert current directory name to a package name.",
            ))?;

            println!("Initializing new package: \"{name}\"");

            init_package(name)?;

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

fn init_package(name: &str) -> Result<()> {
    fs::write(
        "flake.nix",
        "
{{
description = \"TODO: description of this package.\";

inputs = {{
nixpkgs.url = \"github:NixOS/nixpkgs/nixos-unstable\";
flake-utils.url = \"github:numtide/flake-utils\";
}};

outputs = {{ self, nixpkgs, flake-utils }}:
flake-utils.lib.eachDefaultSystem (system:
let
    pkgs = nixpkgs.legacyPackages.${{system}};

    agdaWithPkgs = pkgs.agda.withPackages (p: [
        p.standard-library
    ]);
in
    {{
        devShells.default = pkgs.mkShell {{
            buildInputs = [
                agdaWithPkgs
            ];
        }};
    }}
);
}}
"
        .trim_start(),
    )?;

    fs::write(
        format!("{name}.agda-lib"),
        format!(
            "
name: ${name}
include: src
depend: standard-library
"
        )
        .trim_start(),
    )?;

    fs::write(
        ".gitignore",
        "
build
.agdai
"
        .trim_start(),
    )?;

    fs::create_dir("src/")?;

    fs::write(
        "src/Everything.agda",
        "
module Everything where
"
        .trim_start(),
    )?;

    Ok(())
}
