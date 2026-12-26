mod highlight;
mod project;

#[cfg(test)]
mod tests;

use clap::{Args, Parser, Subcommand, ValueEnum};
use linguini_format::format_path_source;
use std::fmt::{self, Display};
use std::fs;
use std::io;
use std::path::PathBuf;

pub use project::{build_project, check_project, init_project};

pub type CliResult<T> = Result<T, CliError>;

#[derive(Debug)]
pub enum CliError {
    Args(clap::Error),
    Config(linguini_config::ConfigError),
    Diagnostics(String),
    MachineDiagnostics(String),
    Format(linguini_format::FormatError),
    Io { path: PathBuf, source: io::Error },
}

impl Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Args(error) => Display::fmt(error, f),
            Self::Config(error) => Display::fmt(error, f),
            Self::Diagnostics(output) | Self::MachineDiagnostics(output) => f.write_str(output),
            Self::Format(error) => Display::fmt(error, f),
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
        }
    }
}

impl std::error::Error for CliError {}

impl From<clap::Error> for CliError {
    fn from(error: clap::Error) -> Self {
        Self::Args(error)
    }
}

impl From<linguini_config::ConfigError> for CliError {
    fn from(error: linguini_config::ConfigError) -> Self {
        Self::Config(error)
    }
}

#[derive(Debug, Parser)]
#[command(
    name = "linguini",
    version,
    about = "Experimental localization toolkit CLI"
)]
pub struct Cli {
    #[command(subcommand)]
    command: CliCommand,
}

#[derive(Debug, Clone, Eq, PartialEq, Subcommand)]
enum CliCommand {
    /// Create a Linguini project skeleton
    Init,
    /// Parse configured schema and locale files and report diagnostics
    Check(DiagnosticArgs),
    /// Apply analyzer quick fixes such as missing locale files and message stubs
    Fix(FixArgs),
    /// Build the localization project and write configured codegen outputs
    Build(BuildArgs),
    /// Generate rendered sample data for configured locales and enum variants
    Generate,
    /// Format `.lgs` and `.lgl` files
    Format(FormatArgs),
    /// Emit parser-backed highlight tokens as JSON for one `.lgs` or `.lgl` file
    Highlight { path: PathBuf },
    /// Start the Linguini language server over stdio
    Lsp,
}

#[derive(Debug, Clone, Eq, PartialEq, Args)]
pub(crate) struct BuildArgs {
    #[command(flatten)]
    diagnostics: DiagnosticArgs,
    /// Also generate into a project-relative build output directory (repeatable)
    #[arg(long = "emit-dir", value_name = "DIRECTORY")]
    emit_dirs: Vec<PathBuf>,
    /// Update declarations in an additional build output directory (repeatable)
    #[arg(long = "emit-declaration-dir", value_name = "DIRECTORY")]
    emit_declaration_dirs: Vec<PathBuf>,
    /// Emit project-specific Svelte message and locale bindings
    #[arg(long)]
    svelte: bool,
    /// Import a request-local locale getter from an integration runtime
    #[arg(long, value_name = "MODULE", requires = "svelte")]
    svelte_host_module: Option<String>,
}

#[derive(Debug, Clone, Eq, PartialEq, Args)]
pub(crate) struct FixArgs {
    /// Apply every available automatic fix
    #[arg(long)]
    pub(crate) all: bool,
    /// Apply every available fix of this type, for example `missing-messages`
    #[arg(long = "type")]
    pub(crate) types: Vec<String>,
    /// Limit fixes to one project file
    #[arg(long)]
    pub(crate) file: Option<PathBuf>,
    /// Fix ids printed by `linguini check`, for example `missing-messages:shop:ru`
    pub(crate) ids: Vec<String>,
}

#[derive(Debug, Clone, Eq, PartialEq, Args)]
pub(crate) struct DiagnosticArgs {
    /// Exit unsuccessfully when the project emits any warning
    #[arg(long)]
    pub(crate) deny_warnings: bool,
    /// Select diagnostic output for terminals, CI, or editor integrations
    #[arg(long, value_enum, default_value = "human")]
    pub(crate) format: DiagnosticFormat,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, ValueEnum)]
pub(crate) enum DiagnosticFormat {
    Human,
    Json,
    Sarif,
}

#[derive(Debug, Clone, Eq, PartialEq, Args)]
pub(crate) struct FormatArgs {
    /// Check whether files are already formatted without writing changes
    #[arg(long)]
    pub(crate) check: bool,
    /// Files to format. Defaults to discovered schema and locale files.
    pub(crate) paths: Vec<PathBuf>,
}

pub fn run(
    args: impl IntoIterator<Item = String>,
    current_dir: io::Result<PathBuf>,
) -> CliResult<String> {
    let root = current_dir.map_err(|source| CliError::Io {
        path: PathBuf::from("."),
        source,
    })?;
    let cli = Cli::try_parse_from(std::iter::once("linguini".to_owned()).chain(args))?;
    let root = project::canonical_project_root(&root)?;

    match cli.command {
        CliCommand::Init => init_project(&root),
        CliCommand::Check(args) => {
            project::check_project_with_options(&root, args.deny_warnings, args.format)
        }
        CliCommand::Fix(args) => project::fix_project(&root, &args),
        CliCommand::Build(args) => project::build_project_with_emissions(
            &root,
            args.diagnostics.deny_warnings,
            args.diagnostics.format,
            &args.emit_dirs,
            &args.emit_declaration_dirs,
            args.svelte,
            args.svelte_host_module.as_deref(),
        ),
        CliCommand::Generate => project::generate_project_data(&root),
        CliCommand::Format(args) => format_project(&root, &args),
        CliCommand::Highlight { path } => highlight::highlight_file(&root, &path),
        CliCommand::Lsp => lsp_result(linguini_lsp::try_run_stdio_blocking()),
    }
}

fn lsp_result(result: io::Result<()>) -> CliResult<String> {
    result.map(|()| String::new()).map_err(|error| {
        CliError::Diagnostics(format!("failed to start Linguini language server: {error}"))
    })
}

fn format_project(root: &std::path::Path, args: &FormatArgs) -> CliResult<String> {
    let canonical_root = project::canonical_project_root(root)?;
    let paths = if args.paths.is_empty() {
        let config_path = root.join(linguini_config::DEFAULT_CONFIG_FILE);
        let config_source = fs::read_to_string(&config_path).map_err(|source| CliError::Io {
            path: config_path,
            source,
        })?;
        let config = linguini_config::parse_config(&config_source)?;
        linguini_config::discover_schema_files(root.join(config.paths().schema()))?
            .iter()
            .map(|file| file.path.clone())
            .chain(
                linguini_config::discover_locale_files(root.join(config.paths().locale()))?
                    .iter()
                    .map(|file| file.path.clone()),
            )
            .collect()
    } else {
        args.paths.clone()
    };

    let mut changed = Vec::new();
    for relative_path in paths {
        let path = project::resolve_project_file(root, &relative_path)?;
        let source = fs::read_to_string(&path).map_err(|source| CliError::Io {
            path: path.clone(),
            source,
        })?;
        let formatted = format_path_source(&path, &source).map_err(CliError::Format)?;
        if formatted != source {
            changed.push(project::path_for_output(&canonical_root, &path));
            if !args.check {
                project::atomic_write_file_if_unchanged(
                    &path,
                    project::source_digest(&source),
                    &formatted,
                )?;
            }
        }
    }

    if args.check && !changed.is_empty() {
        return Err(CliError::Diagnostics(format!(
            "format check failed:\n{}\n",
            changed.join("\n")
        )));
    }

    if changed.is_empty() {
        Ok("format: ok\n".to_owned())
    } else {
        Ok(format!("formatted files:\n{}\n", changed.join("\n")))
    }
}
