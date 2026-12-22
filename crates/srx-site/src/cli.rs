use crate::error::SiteError;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SiteTarget {
    GhPages,
    Website,
}

impl SiteTarget {
    pub fn parse(raw: &str) -> Result<Self, SiteError> {
        match raw.trim() {
            "gh-pages" => Ok(Self::GhPages),
            "website" => Ok(Self::Website),
            other => Err(SiteError::CliUsage(format!(
                "Unknown target '{other}'. Expected 'gh-pages' or 'website'."
            ))),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::GhPages => "gh-pages",
            Self::Website => "website",
        }
    }

    pub fn default_origin(self) -> &'static str {
        match self {
            Self::GhPages => "https://sharbhdev.github.io",
            Self::Website => "https://sharbh.dev",
        }
    }

    pub fn default_base_path(self) -> &'static str {
        match self {
            Self::GhPages => "/sharbh",
            Self::Website => "/",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildMode {
    Slim,
    Full,
}

impl BuildMode {
    pub fn parse(raw: &str) -> Result<Self, SiteError> {
        match raw.trim() {
            "slim" => Ok(Self::Slim),
            "full" => Ok(Self::Full),
            other => Err(SiteError::CliUsage(format!(
                "Unknown mode '{other}'. Expected 'slim' or 'full'."
            ))),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Slim => "slim",
            Self::Full => "full",
        }
    }
}

#[derive(Debug, Clone)]
pub struct BuildOptions {
    pub target: SiteTarget,
    pub repo: PathBuf,
    pub out: PathBuf,
    pub origin: String,
    pub base_path: String,
    pub mode: BuildMode,
    pub release_manifest: Option<PathBuf>,
    pub arcade_dir: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct CheckOptions {
    pub repo: PathBuf,
    pub verify_targets: Vec<SiteTarget>,
    pub mode: BuildMode,
    pub out: Option<PathBuf>,
    pub release_manifest: Option<PathBuf>,
    pub arcade_dir: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub enum Command {
    Build(BuildOptions),
    Check(CheckOptions),
    Help,
    Version,
}

pub fn usage_text() -> &'static str {
    "Usage:
  srx-site build --target gh-pages|website --repo <dir> --out <dir> --origin <url> --base-path <path> [--mode slim|full] [--release-manifest <file>] [--arcade-dir <dir>]
  srx-site check --repo <dir> [--verify-target gh-pages|website ...] [--mode slim|full] [--out <dir>] [--release-manifest <file>] [--arcade-dir <dir>]
  srx-site --help | --version"
}

fn is_bidi_override(c: char) -> bool {
    matches!(
        c,
        '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}' | '\u{061C}'
    )
}

pub fn validate_origin(origin: &str) -> Result<(), SiteError> {
    if origin.is_empty()
        || origin.len() > 256
        || origin.contains('\\')
        || origin
            .chars()
            .any(|c| c == '\0' || c.is_control() || c.is_whitespace() || is_bidi_override(c))
    {
        return Err(SiteError::CliUsage(format!(
            "Invalid origin URL '{origin}'."
        )));
    }
    let rest = origin
        .strip_prefix("https://")
        .or_else(|| origin.strip_prefix("http://"))
        .ok_or_else(|| {
            SiteError::CliUsage(format!("Origin must use http:// or https://: '{origin}'."))
        })?;
    if rest.is_empty() || rest.contains(['/', '?', '#', '@']) {
        return Err(SiteError::CliUsage(format!(
            "Origin must contain only scheme and host authority: '{origin}'."
        )));
    }
    Ok(())
}

pub fn validate_base_path(base_path: &str) -> Result<(), SiteError> {
    if base_path.is_empty()
        || base_path.len() > 128
        || !base_path.starts_with('/')
        || base_path.contains("..")
        || base_path.contains(['\\', '?', '#'])
        || base_path
            .chars()
            .any(|c| c == '\0' || c.is_control() || c.is_whitespace() || is_bidi_override(c))
    {
        return Err(SiteError::CliUsage(format!(
            "Invalid base path '{base_path}'."
        )));
    }
    Ok(())
}

fn next_value(args: &[String], idx: &mut usize, flag: &str) -> Result<String, SiteError> {
    *idx += 1;
    args.get(*idx)
        .cloned()
        .ok_or_else(|| SiteError::CliUsage(format!("Missing value for flag '{flag}'.")))
}

pub fn parse_args(args: &[String]) -> Result<Command, SiteError> {
    let Some(first) = args.first().map(String::as_str) else {
        return Err(SiteError::CliUsage(format!(
            "Missing subcommand.\n{}",
            usage_text()
        )));
    };
    match first {
        "-h" | "--help" | "help" => Ok(Command::Help),
        "-V" | "--version" | "version" => Ok(Command::Version),
        "build" => parse_build(&args[1..]),
        "check" => parse_check(&args[1..]),
        other => Err(SiteError::CliUsage(format!(
            "Unknown subcommand '{other}'.\n{}",
            usage_text()
        ))),
    }
}

fn parse_build(args: &[String]) -> Result<Command, SiteError> {
    let mut target: Option<SiteTarget> = None;
    let mut repo = PathBuf::from(".");
    let mut out: Option<PathBuf> = None;
    let mut origin: Option<String> = None;
    let mut base_path: Option<String> = None;
    let mut mode = BuildMode::Slim;
    let mut release_manifest: Option<PathBuf> = None;
    let mut arcade_dir: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        match flag {
            "-h" | "--help" => return Ok(Command::Help),
            "--target" => target = Some(SiteTarget::parse(&next_value(args, &mut i, flag)?)?),
            "--repo" => repo = PathBuf::from(next_value(args, &mut i, flag)?),
            "--out" => out = Some(PathBuf::from(next_value(args, &mut i, flag)?)),
            "--origin" => origin = Some(next_value(args, &mut i, flag)?),
            "--base-path" => base_path = Some(next_value(args, &mut i, flag)?),
            "--mode" => mode = BuildMode::parse(&next_value(args, &mut i, flag)?)?,
            "--release-manifest" => {
                release_manifest = Some(PathBuf::from(next_value(args, &mut i, flag)?));
            }
            "--arcade-dir" => {
                arcade_dir = Some(PathBuf::from(next_value(args, &mut i, flag)?));
            }
            other => {
                return Err(SiteError::CliUsage(format!(
                    "Unknown flag '{other}' for build."
                )));
            }
        }
        i += 1;
    }

    let resolved_target = target.ok_or_else(|| {
        SiteError::CliUsage("build requires '--target gh-pages|website'.".to_owned())
    })?;
    let resolved_out =
        out.ok_or_else(|| SiteError::CliUsage("build requires '--out <dir>'.".to_owned()))?;

    let resolved_origin = origin.unwrap_or_else(|| resolved_target.default_origin().to_owned());
    let resolved_base_path =
        base_path.unwrap_or_else(|| resolved_target.default_base_path().to_owned());
    validate_origin(&resolved_origin)?;
    validate_base_path(&resolved_base_path)?;

    Ok(Command::Build(BuildOptions {
        target: resolved_target,
        repo,
        out: resolved_out,
        origin: resolved_origin,
        base_path: resolved_base_path,
        mode,
        release_manifest,
        arcade_dir,
    }))
}

fn parse_check(args: &[String]) -> Result<Command, SiteError> {
    let mut repo = PathBuf::from(".");
    let mut verify_targets: Vec<SiteTarget> = Vec::new();
    let mut mode = BuildMode::Slim;
    let mut out: Option<PathBuf> = None;
    let mut release_manifest: Option<PathBuf> = None;
    let mut arcade_dir: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        match flag {
            "-h" | "--help" => return Ok(Command::Help),
            "--repo" => repo = PathBuf::from(next_value(args, &mut i, flag)?),
            "--verify-target" => {
                verify_targets.push(SiteTarget::parse(&next_value(args, &mut i, flag)?)?);
            }
            "--mode" => mode = BuildMode::parse(&next_value(args, &mut i, flag)?)?,
            "--out" => out = Some(PathBuf::from(next_value(args, &mut i, flag)?)),
            "--release-manifest" => {
                release_manifest = Some(PathBuf::from(next_value(args, &mut i, flag)?));
            }
            "--arcade-dir" => {
                arcade_dir = Some(PathBuf::from(next_value(args, &mut i, flag)?));
            }
            other => {
                return Err(SiteError::CliUsage(format!(
                    "Unknown flag '{other}' for check."
                )));
            }
        }
        i += 1;
    }

    if verify_targets.is_empty() {
        verify_targets = vec![SiteTarget::GhPages, SiteTarget::Website];
    }

    Ok(Command::Check(CheckOptions {
        repo,
        verify_targets,
        mode,
        out,
        release_manifest,
        arcade_dir,
    }))
}
