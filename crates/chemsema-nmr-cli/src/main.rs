use std::{fs, path::PathBuf, process::ExitCode};

use chemsema_nmr::{
    validate_request, validate_rule_manifest, PredictionEngine, PredictionRequestV1, RuleManifestV1,
};
use clap::{Parser, Subcommand};
use serde::Serialize;

#[derive(Debug, Parser)]
#[command(name = "chemsema-nmr")]
#[command(about = "Deterministic NMR prediction for ChemSema")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Capabilities {
        #[arg(long)]
        pretty: bool,
        #[arg(long, default_value = "rules/manifest.v1.json")]
        rules: PathBuf,
    },
    ValidateRequest {
        request: PathBuf,
    },
    ValidateRules {
        manifest: PathBuf,
    },
    Predict {
        request: PathBuf,
        #[arg(long)]
        pretty: bool,
        #[arg(long, default_value = "rules/manifest.v1.json")]
        rules: PathBuf,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("chemsema-nmr: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Command::Capabilities { pretty, rules } => {
            let engine = load_engine(&rules)?;
            write_json(&engine.capabilities(), pretty)
        }
        Command::ValidateRequest { request } => {
            let request: PredictionRequestV1 = read_json(&request)?;
            validate_request(&request).map_err(|error| error.to_string())?;
            println!("valid");
            Ok(())
        }
        Command::ValidateRules { manifest } => {
            let manifest: RuleManifestV1 = read_json(&manifest)?;
            validate_rule_manifest(&manifest).map_err(|error| error.to_string())?;
            println!("valid");
            Ok(())
        }
        Command::Predict {
            request,
            pretty,
            rules,
        } => {
            let request: PredictionRequestV1 = read_json(&request)?;
            let engine = load_engine(&rules)?;
            let response = engine.predict(request).map_err(|error| error.to_string())?;
            write_json(&response, pretty)
        }
    }
}

fn load_engine(path: &PathBuf) -> Result<PredictionEngine, String> {
    let manifest: RuleManifestV1 = read_json(path)?;
    PredictionEngine::new(manifest).map_err(|error| error.to_string())
}

fn read_json<T: serde::de::DeserializeOwned>(path: &PathBuf) -> Result<T, String> {
    let source = fs::read_to_string(path)
        .map_err(|error| format!("failed to read {}: {error}", path.display()))?;
    serde_json::from_str(&source)
        .map_err(|error| format!("failed to parse {}: {error}", path.display()))
}

fn write_json<T: Serialize>(value: &T, pretty: bool) -> Result<(), String> {
    let output = if pretty {
        serde_json::to_string_pretty(value)
    } else {
        serde_json::to_string(value)
    }
    .map_err(|error| error.to_string())?;
    println!("{output}");
    Ok(())
}
