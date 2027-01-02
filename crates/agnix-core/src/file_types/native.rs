//! Native Pi, Antigravity CLI and Grok paths, before generic filename matches.
use super::FileType;
use std::path::{Component, Path};
mod resources;
pub(crate) use resources::{
    Resource, SkillVersionCache, antigravity_at_least, configured_skill_resource, resource_owner,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tool {
    Pi,
    Antigravity,
    Grok,
    Omp,
}

fn foreign_plugin_namespace(path: &Path) -> bool {
    components(path).iter().any(|part| {
        matches!(
            part.as_str(),
            ".claude"
                | ".claude-plugin"
                | ".codex"
                | ".codex-plugin"
                | ".cursor"
                | ".cursor-plugin"
                | ".copilot"
                | ".copilot-plugin"
                | ".github"
        )
    })
}

pub(crate) fn home_dir() -> Option<std::path::PathBuf> {
    #[cfg(feature = "filesystem")]
    {
        dirs::home_dir()
    }
    #[cfg(not(feature = "filesystem"))]
    {
        std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(std::path::PathBuf::from)
    }
}

pub(crate) fn selected(config: &crate::config::LintConfig) -> Option<Tool> {
    fn from_name(name: &str) -> Option<Tool> {
        match name.to_ascii_lowercase().as_str() {
            "pi" | "pi-coding-agent" => Some(Tool::Pi),
            "antigravity" | "agy" => Some(Tool::Antigravity),
            "grok-code" | "grok" => Some(Tool::Grok),
            "omp" | "oh-my-pi" => Some(Tool::Omp),
            _ => None,
        }
    }
    if config.tools().is_empty() {
        return config.target().tool_name().and_then(from_name);
    }
    let first = from_name(config.tools().first()?)?;
    config
        .tools()
        .iter()
        .all(|name| from_name(name) == Some(first))
        .then_some(first)
}

/// The schema ID Pi publishes for `mcp.json` from v1.8.0.
const PI_MCP_SCHEMA: &str = "https://pi.dev/schemas/mcp.schema.json";

/// An MCP file that another client reads from this location, whatever
/// `$schema` it carries: `.mcp.json` (Claude Code, Copilot CLI, Codex
/// plugins), `mcp-config.json` (Copilot CLI) and any MCP file under another
/// client's directory.
fn client_owned_mcp(path: &Path) -> bool {
    let parts = components(path);
    parts
        .last()
        .is_some_and(|name| matches!(name.as_str(), ".mcp.json" | "mcp-config.json"))
        || foreign_plugin_namespace(path)
        || parts
            .iter()
            .any(|part| matches!(part.as_str(), ".vscode" | ".kiro"))
}

fn content_value(content: &str) -> Option<serde_json::Value> {
    let (blanked, _) =
        crate::schemas::kiro_json::blank_jsonc(content.trim_start_matches('\u{feff}'));
    serde_json::from_str(&blanked).ok()
}

pub(crate) fn hinted_basename(content: &str) -> Option<&'static str> {
    let value = content_value(content)?;
    match value.get("$schema")?.as_str()? {
        "https://pi.dev/schemas/settings.schema.json" => Some("settings.json"),
        "https://pi.dev/schemas/models.schema.json" => Some("models.json"),
        "https://pi.dev/schemas/keybindings.schema.json" => Some("keybindings.json"),
        "https://pi.dev/schemas/theme.schema.json" => Some("theme.json"),
        PI_MCP_SCHEMA => Some("mcp.json"),
        "https://antigravity.google/schemas/v1/settings.json" => Some("settings.json"),
        "https://antigravity.google/schemas/v1/plugin.json" => Some("plugin.json"),
        _ => None,
    }
}

/// Known schema IDs identify a bundled format. No schema URL is fetched.
pub(crate) fn refine_content(path: &Path, content: &str, detected: FileType) -> FileType {
    let ambiguous_settings = detected == FileType::Hooks
        && path.file_name().and_then(|name| name.to_str()) == Some("settings.json")
        && !components(path).iter().any(|part| part == ".claude");
    let generic_mcp = detected == FileType::Mcp;
    if !matches!(detected, FileType::Unknown | FileType::Plugin)
        && !ambiguous_settings
        && !generic_mcp
    {
        return detected;
    }
    let Some(value) = content_value(content) else {
        return detected;
    };
    if generic_mcp {
        // A generic MCP file becomes Pi's only by Pi's own MCP schema ID, and
        // never in a location another client reads. Every other MCP file,
        // tagged or not, keeps the generic and client-specific MCP rules.
        let pi_mcp = value.get("$schema").and_then(serde_json::Value::as_str)
            == Some(PI_MCP_SCHEMA)
            && !client_owned_mcp(path);
        return if pi_mcp { FileType::PiConfig } else { detected };
    }
    if path.file_name().and_then(|p| p.to_str()) == Some("package.json")
        && (value.get("pi").is_some()
            || value
                .get("keywords")
                .and_then(serde_json::Value::as_array)
                .is_some_and(|items| items.iter().any(|item| item.as_str() == Some("pi-package"))))
    {
        return FileType::PiConfig;
    }
    let schema = value
        .get("$schema")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    if [
        "https://pi.dev/schemas/settings.schema.json",
        "https://pi.dev/schemas/models.schema.json",
        "https://pi.dev/schemas/keybindings.schema.json",
        "https://pi.dev/schemas/theme.schema.json",
        PI_MCP_SCHEMA,
    ]
    .contains(&schema)
    {
        return FileType::PiConfig;
    }
    if [
        "https://antigravity.google/schemas/v1/settings.json",
        "https://antigravity.google/schemas/v1/plugin.json",
    ]
    .contains(&schema)
    {
        return FileType::AntigravityConfig;
    }
    detected
}

fn small_json(path: &Path, fs: &dyn crate::fs::FileSystem) -> Option<serde_json::Value> {
    let metadata = fs.symlink_metadata(path).ok()?;
    if !metadata.is_file
        || metadata.is_symlink
        || metadata.len > crate::file_utils::DEFAULT_MAX_FILE_SIZE
    {
        return None;
    }
    let content = fs.read_to_string(path).ok()?;
    if content.len() as u64 > crate::file_utils::DEFAULT_MAX_FILE_SIZE {
        return None;
    }
    content_value(&content)
}

/// Strong plugin/package markers distinguish otherwise shared resource paths.
pub(crate) fn plugin_owner(
    path: &Path,
    fs: &dyn crate::fs::FileSystem,
    scope: Option<Tool>,
) -> Option<(Tool, std::path::PathBuf, serde_json::Value)> {
    for root in path.parent()?.ancestors() {
        for (marker, tool) in [
            (".antigravity-plugin/plugin.json", Tool::Antigravity),
            (".grok-plugin/plugin.json", Tool::Grok),
            (".omp-plugin/plugin.json", Tool::Omp),
        ] {
            if let Some(value) = small_json(&root.join(marker), fs) {
                return Some((tool, root.to_path_buf(), value));
            }
        }
        if let Some(value) = small_json(&root.join("plugin.json"), fs) {
            let schema = value.get("$schema").and_then(serde_json::Value::as_str);
            let root_parts = components(&native_path(root));
            let tool = match schema {
                Some("https://antigravity.google/schemas/v1/plugin.json") => {
                    Some(Tool::Antigravity)
                }
                _ if grok_relative(root)
                    .first()
                    .is_some_and(|part| part == "plugins") =>
                {
                    Some(Tool::Grok)
                }
                _ if !foreign_plugin_namespace(path)
                    && root_parts
                        .iter()
                        .rposition(|part| part == ".omp")
                        .is_some_and(|idx| {
                            let tail = &root_parts[idx + 1..];
                            tail.len() == 2 && tail[0] == "plugins"
                        }) =>
                {
                    Some(Tool::Omp)
                }
                _ if AGY_PROJECT_FOLDERS
                    .iter()
                    .any(|folder| sequence(&components(root), &[folder, "plugins"]))
                    || sequence(&components(root), &[".gemini", "config", "plugins"])
                    || sequence(
                        &components(root),
                        &[".gemini", "antigravity-cli", "plugins"],
                    ) =>
                {
                    Some(Tool::Antigravity)
                }
                _ => scope.filter(|tool| {
                    !foreign_plugin_namespace(path)
                        && matches!(tool, Tool::Antigravity | Tool::Grok | Tool::Omp)
                }),
            };
            if let Some(tool) = tool {
                return Some((tool, root.to_path_buf(), value));
            }
        }
        if let Some(value) = small_json(&root.join("package.json"), fs) {
            if value.get("pi").is_some()
                || value
                    .get("keywords")
                    .and_then(serde_json::Value::as_array)
                    .is_some_and(|items| {
                        items.iter().any(|item| item.as_str() == Some("pi-package"))
                    })
            {
                return Some((Tool::Pi, root.to_path_buf(), value));
            }
        }
        if fs.exists(&root.join(".git")) {
            break;
        }
    }
    None
}

pub(crate) fn refine(
    path: &Path,
    detected: FileType,
    config: &crate::config::LintConfig,
    project_root: Option<&Path>,
) -> FileType {
    let fs = config.fs().as_ref();
    let scope = selected(config);
    if let Some(resource) = resources::configured_resource(path, config, project_root) {
        return resource.file_type();
    }
    let filename = path.file_name().and_then(|p| p.to_str()).unwrap_or("");
    let json_file = path.extension().and_then(|p| p.to_str()) == Some("json");
    if detected == FileType::Unknown
        && !json_file
        && !matches!(
            filename,
            "package.json" | "plugin.json" | "settings.json" | "models.json" | "keybindings.json"
        )
    {
        return detected;
    }
    if detected == FileType::GenericMarkdown
        && scope.is_none()
        && !components(path).iter().any(|part| {
            matches!(
                part.as_str(),
                "agents" | "rules" | "skills" | "prompts" | "commands"
            )
        })
    {
        return detected;
    }
    if detected == FileType::Skill && detect(path) == Some(FileType::Skill) {
        return detected;
    }
    if !matches!(
        detected,
        FileType::Unknown
            | FileType::Plugin
            | FileType::Agent
            | FileType::Hooks
            | FileType::GenericMarkdown
            | FileType::Mcp
            | FileType::Skill
    ) {
        return detected;
    }
    let name = path.file_name().and_then(|p| p.to_str()).unwrap_or("");
    if json_file
        || matches!(
            name,
            "package.json" | "plugin.json" | "settings.json" | "models.json" | "keybindings.json"
        )
    {
        if let Some(value) = small_json(path, fs) {
            let text = value.to_string();
            let refined = refine_content(path, &text, detected);
            if refined != detected {
                return refined;
            }
        }
    }
    if let Some((tool, root, _manifest)) = plugin_owner(path, fs, scope) {
        let relative = path
            .strip_prefix(&root)
            .ok()
            .map(components)
            .unwrap_or_default();
        let first = relative.first().map(String::as_str);
        if tool == Tool::Pi && name == "package.json" && path.parent() == Some(root.as_path()) {
            return FileType::PiConfig;
        }
        if tool == Tool::Antigravity {
            if matches!(name, "plugin.json" | "mcp_config.json" | "hooks.json") {
                return FileType::AntigravityConfig;
            }
            if path.extension().and_then(|s| s.to_str()) == Some("md") {
                if first == Some("agents") {
                    return FileType::AntigravityAgent;
                }
                if first == Some("rules") {
                    return FileType::AntigravityRule;
                }
                if name == "SKILL.md" && first == Some("skills") {
                    return FileType::Skill;
                }
            }
        }
        if tool == Tool::Grok {
            if matches!(name, "plugin.json" | ".mcp.json" | ".lsp.json")
                || (first == Some("hooks")
                    && path.extension().and_then(|s| s.to_str()) == Some("json"))
            {
                return FileType::GrokConfig;
            }
            if first == Some("agents") && path.extension().and_then(|s| s.to_str()) == Some("md") {
                return FileType::GrokAgent;
            }
        }
        if tool == Tool::Omp {
            if name == "plugin.json"
                && (path.parent() == Some(root.as_path())
                    || relative.as_slice() == [".omp-plugin", "plugin.json"])
            {
                return FileType::OmpConfig;
            }
            if first == Some("agents") && path.extension().and_then(|s| s.to_str()) == Some("md") {
                return FileType::Unknown;
            }
        }
    }
    if name == "plugin.json" && !foreign_plugin_namespace(path) {
        return match scope {
            Some(Tool::Antigravity) => FileType::AntigravityConfig,
            Some(Tool::Grok) => FileType::GrokConfig,
            Some(Tool::Omp) => FileType::OmpConfig,
            _ => detected,
        };
    }
    detected
}

pub(crate) fn components(path: &Path) -> Vec<String> {
    path.components()
        .filter_map(|part| match part {
            Component::Normal(name) => name.to_str().map(str::to_ascii_lowercase),
            _ => None,
        })
        .collect()
}

fn remap_home(path: &Path, home: &Path, namespace: &Path) -> Option<std::path::PathBuf> {
    // Vendor home overrides identify an exact directory. A relative setting
    // cannot establish ownership of arbitrary workspace paths.
    if !home.is_absolute() || !path.is_absolute() {
        return None;
    }
    path.strip_prefix(home)
        .ok()
        .map(|tail| namespace.join(tail))
}

pub(crate) fn native_path(path: &Path) -> std::path::PathBuf {
    for (variable, namespace) in [
        ("PI_CONFIG_DIR", ".omp"),
        ("PI_CODING_AGENT_DIR", ".pi/agent"),
        ("GROK_HOME", ".grok"),
    ] {
        if let Some(remapped) = std::env::var_os(variable)
            .and_then(|home| remap_home(path, Path::new(&home), Path::new(namespace)))
        {
            return remapped;
        }
    }
    path.to_path_buf()
}

pub(crate) fn sequence(parts: &[String], names: &[&str]) -> bool {
    parts
        .windows(names.len())
        .any(|window| window.iter().zip(names).all(|(a, b)| a == b))
}

pub(crate) fn pi_project(path: &Path) -> bool {
    let parts = components(&native_path(path));
    parts.iter().any(|part| part == ".pi") && !sequence(&parts, &[".pi", "agent"])
}

pub(crate) fn pi_resource(path: &Path, resource: &str) -> bool {
    let parts = components(&native_path(path));
    let Some(index) = parts.iter().rposition(|part| part == ".pi") else {
        return false;
    };
    let tail = &parts[index + 1..];
    let tail = if tail.first().is_some_and(|part| part == "agent") {
        &tail[1..]
    } else {
        tail
    };
    tail.first().is_some_and(|part| part == resource)
        && (!matches!(resource, "prompts" | "themes") || tail.len() == 2)
}

/// Components beneath the actual Grok namespace, not unrelated ancestors.
pub(crate) fn grok_relative(path: &Path) -> Vec<String> {
    let path = native_path(path);
    let parts = components(&path);
    let index = parts
        .iter()
        .enumerate()
        .filter_map(|(index, part)| {
            if part == ".grok" {
                Some(index)
            } else if path.starts_with("/etc/grok")
                && index == 0
                && part == "etc"
                && parts.get(index + 1).is_some_and(|next| next == "grok")
            {
                Some(index + 1)
            } else {
                None
            }
        })
        .max();
    index.map_or_else(Vec::new, |index| parts[index + 1..].to_vec())
}

/// Folder names Antigravity reads as a project customization folder:
/// "Antigravity also recognizes folders named `.agent/`, `_agents/`, and
/// `_agent/`. Use `.agents/` for new projects." (customization discovery).
pub(crate) const AGY_PROJECT_FOLDERS: &[&str] = &[".agents", ".agent", "_agents", "_agent"];

/// The components below the innermost Antigravity root in a path: a project
/// customization folder, `.antigravity-plugin/`, `~/.gemini/config/` or
/// `~/.gemini/antigravity-cli/`.
fn antigravity_tail(parts: &[String]) -> Option<&[String]> {
    let index = parts
        .iter()
        .enumerate()
        .filter_map(|(index, part)| {
            if AGY_PROJECT_FOLDERS.contains(&part.as_str()) || part == ".antigravity-plugin" {
                Some(index)
            } else if part == ".gemini"
                && parts
                    .get(index + 1)
                    .is_some_and(|next| matches!(next.as_str(), "config" | "antigravity-cli"))
            {
                Some(index + 1)
            } else {
                None
            }
        })
        .max()?;
    Some(&parts[index + 1..])
}

/// Whether `path` is a file at the root of a plugin folder below an
/// Antigravity root (`<root>/plugins/<name>/<file>`), the place where
/// `detect` reads a plugin's `hooks.json`. A directory named `plugins`
/// above the root does not count.
pub(crate) fn antigravity_plugin_root_file(path: &Path) -> bool {
    let parts = components(&native_path(path));
    antigravity_tail(&parts).is_some_and(|tail| tail.len() == 3 && tail[0] == "plugins")
}

fn valid_abs_env_dir(value: Option<&std::ffi::OsStr>) -> Option<&Path> {
    let raw = value?;
    if raw.is_empty() {
        return None;
    }
    let dir = Path::new(raw);
    dir.is_absolute().then_some(dir)
}

/// The YAML config files OMP reads from the agent directory that
/// `PI_CODING_AGENT_DIR` relocates. Pi's own config files are JSON, so the
/// YAML names identify OMP even though the variable is shared.
fn omp_agent_dir_file(path: &Path) -> bool {
    omp_agent_dir_file_with(
        path,
        valid_abs_env_dir(std::env::var_os("PI_CONFIG_DIR").as_deref()).is_some(),
        std::env::var_os("PI_CODING_AGENT_DIR").as_deref(),
    )
}

/// Pure form of `omp_agent_dir_file` for tests: `config_dir_set` is
/// whether `PI_CONFIG_DIR` is set to an absolute directory (an OMP-only
/// signal), and `agent_dir` is the value of `PI_CODING_AGENT_DIR`, if set.
fn omp_agent_dir_file_with(
    path: &Path,
    config_dir_set: bool,
    agent_dir: Option<&std::ffi::OsStr>,
) -> bool {
    let Some(dir) = valid_abs_env_dir(agent_dir) else {
        return false;
    };
    if !path.is_absolute() {
        return false;
    }
    // Only the agent root itself: a descendant such as `agent/sub/config.yml`
    // is not an OMP agent config file.
    let Ok(tail) = path.strip_prefix(dir) else {
        return false;
    };
    if tail.components().count() != 1 {
        return false;
    }
    // YAML names identify OMP even though the variable is shared with Pi,
    // whose config files are JSON. `mcp.json` is shared by both, so it
    // needs the OMP-only `PI_CONFIG_DIR` signal to claim it.
    matches!(
        tail.file_name().and_then(|name| name.to_str()),
        Some(
            "config.yml"
                | "config.yaml"
                | "models.yml"
                | "models.yaml"
                | "keybindings.yml"
                | "keybindings.yaml"
        )
    ) || (config_dir_set && tail.file_name().and_then(|name| name.to_str()) == Some("mcp.json"))
}

/// Skills under the `PI_CODING_AGENT_DIR` agent directory when OMP is the
/// configured tool. `PI_CODING_AGENT_DIR` is shared with Pi (both read
/// skills there), but `PI_CONFIG_DIR` is OMP-only, so its presence is the
/// signal that a relocated agent dir belongs to OMP. Without it the Pi
/// check wins, as before.
pub(crate) fn omp_relocated_agent_skills(path: &Path) -> bool {
    omp_relocated_agent_skills_with(
        path,
        valid_abs_env_dir(std::env::var_os("PI_CONFIG_DIR").as_deref()).is_some(),
        std::env::var_os("PI_CODING_AGENT_DIR").as_deref(),
    )
}

/// Pure form of `omp_relocated_agent_skills` for tests.
fn omp_relocated_agent_skills_with(
    path: &Path,
    config_dir_set: bool,
    agent_dir: Option<&std::ffi::OsStr>,
) -> bool {
    if !config_dir_set || !path.is_absolute() {
        return false;
    }
    let Some(dir) = valid_abs_env_dir(agent_dir) else {
        return false;
    };
    let Ok(tail) = path.strip_prefix(dir) else {
        return false;
    };
    tail.components()
        .next()
        .is_some_and(|part| part.as_os_str() == "skills")
}

/// Returns true for an OMP subagent definition (`.omp/agents/`,
/// `~/.omp/agent/agents/`, `~/.omp/profiles/<name>/agent/agents/`,
/// `.omp/plugins/<name>/agents/`, or relocated `$PI_CONFIG_DIR` /
/// `$PI_CODING_AGENT_DIR` equivalents) so Claude Code `CC-AG-*` rules do
/// not fire on OMP's native task-agent Markdown files.
pub(crate) fn is_omp_agents_dir(path: &Path) -> bool {
    let config_dir_set = valid_abs_env_dir(std::env::var_os("PI_CONFIG_DIR").as_deref()).is_some();
    if config_dir_set
        && path.is_absolute()
        && let Some(dir) = valid_abs_env_dir(std::env::var_os("PI_CODING_AGENT_DIR").as_deref())
        && let Ok(tail) = path.strip_prefix(dir)
        && tail
            .components()
            .next()
            .is_some_and(|part| part.as_os_str() == "agents")
    {
        return true;
    }
    let normalized = native_path(path);
    if foreign_plugin_namespace(&normalized) {
        return false;
    }
    let parts = components(&normalized);
    let Some(idx) = parts.iter().rposition(|part| part == ".omp") else {
        return false;
    };
    let tail = &parts[idx + 1..];
    tail.first().is_some_and(|part| part == "agents")
        || (tail.first().is_some_and(|part| part == "agent")
            && tail.get(1).is_some_and(|part| part == "agents"))
        || (tail.len() >= 4 && tail[0] == "profiles" && tail[2] == "agent" && tail[3] == "agents")
        || (tail.len() >= 3 && tail[0] == "plugins" && tail[2] == "agents")
}

pub(crate) fn detect(path: &Path) -> Option<FileType> {
    if omp_agent_dir_file(path) {
        return Some(FileType::OmpConfig);
    }
    let path = native_path(path);
    let parts = components(&path);
    let filename = parts.last()?.as_str();
    let is_md = filename.ends_with(".md");
    let is_json = filename.ends_with(".json");
    if let Some(index) = parts
        .iter()
        .rposition(|part| part == ".omp" || part == ".omp-plugin")
    {
        let tail = &parts[index + 1..];
        if parts[index] == ".omp-plugin" {
            if tail.len() == 1
                && matches!(filename, "plugin.json" | "marketplace.json")
                && !foreign_plugin_namespace(&path)
            {
                return Some(FileType::OmpConfig);
            }
            return None;
        }
        // Strip a named profile (`profiles/<name>/agent/`) or the plain
        // user-level `agent/` prefix; project-level files sit directly
        // under `.omp/`.
        let tail = if tail.len() >= 3 && tail[0] == "profiles" && tail[2] == "agent" {
            &tail[3..]
        } else if tail.first().is_some_and(|part| part == "agent") {
            &tail[1..]
        } else {
            tail
        };
        if filename == "skill.md" && tail.first().is_some_and(|part| part == "skills") {
            return Some(FileType::Skill);
        }
        if tail.len() == 1
            && matches!(
                filename,
                "config.yml"
                    | "config.yaml"
                    | "models.yml"
                    | "models.yaml"
                    | "keybindings.yml"
                    | "keybindings.yaml"
                    | "mcp.json"
            )
        {
            return Some(FileType::OmpConfig);
        }
        if tail.first().is_some_and(|part| part == "plugins")
            && tail.len() >= 3
            && matches!(filename, "plugin.json" | "marketplace.json")
            && !foreign_plugin_namespace(&path)
        {
            return Some(FileType::OmpConfig);
        }
    }
    if parts
        .iter()
        .rev()
        .nth(1)
        .is_some_and(|part| part == ".grok-plugin")
        && matches!(filename, "plugin.json" | "marketplace.json")
    {
        return Some(FileType::GrokConfig);
    }
    if let Some(index) = parts.iter().rposition(|part| part == ".pi") {
        let tail = &parts[index + 1..];
        let tail = if tail.first().is_some_and(|part| part == "agent") {
            &tail[1..]
        } else {
            tail
        };
        if filename == "skill.md" && tail.first().is_some_and(|part| part == "skills") {
            return Some(FileType::Skill);
        }
        if (tail.len() == 1
            && matches!(
                filename,
                "settings.json" | "models.json" | "keybindings.json" | "mcp.json"
            ))
            || (is_json && tail.len() == 2 && tail.first().is_some_and(|part| part == "themes"))
        {
            return Some(FileType::PiConfig);
        }
        if is_md
            && ((tail.len() == 2 && tail.first().is_some_and(|part| part == "prompts"))
                || (tail.len() == 1 && matches!(filename, "system.md" | "append_system.md")))
        {
            return Some(FileType::PiPrompt);
        }
    }
    let agy_cli = sequence(&parts, &[".gemini", "antigravity-cli"]);
    let agy_global = sequence(&parts, &[".gemini", "config"]);
    let agy_project = parts
        .iter()
        .any(|part| AGY_PROJECT_FOLDERS.contains(&part.as_str()));
    let agy_plugin = parts.iter().any(|part| part == ".antigravity-plugin");
    if agy_cli || agy_global || agy_project || agy_plugin {
        let tail = antigravity_tail(&parts)?;
        let plugin = tail.first().is_some_and(|part| part == "plugins") && tail.len() >= 3;
        let relative = if plugin { &tail[2..] } else { tail };
        if filename == "skill.md"
            && relative.first().is_some_and(|part| part == "skills")
            && (agy_cli
                || agy_global
                || plugin
                || parts
                    .iter()
                    .any(|part| matches!(part.as_str(), ".agent" | "_agents" | "_agent")))
        {
            return Some(FileType::Skill);
        }
        if is_md && relative.len() == 2 && relative.first().is_some_and(|part| part == "rules") {
            return Some(FileType::AntigravityRule);
        }
        if is_md && relative.first().is_some_and(|part| part == "agents") {
            return Some(FileType::AntigravityAgent);
        }
        if (relative.len() == 1
            && matches!(filename, "mcp_config.json" | "hooks.json" | "rules.json"))
            || (agy_cli
                && relative.len() == 1
                && matches!(filename, "settings.json" | "keybindings.json"))
            || (agy_global && relative.len() == 1 && filename == "config.json")
            || (filename == "plugin.json" && (agy_plugin || (plugin && relative.len() == 1)))
        {
            return Some(FileType::AntigravityConfig);
        }
    }
    let grok = parts.iter().any(|part| part == ".grok") || path.starts_with("/etc/grok");
    if grok {
        let index = parts
            .iter()
            .enumerate()
            .filter_map(|(index, part)| {
                if part == ".grok" {
                    Some(index)
                } else if path.starts_with("/etc/grok")
                    && index == 0
                    && part == "etc"
                    && parts.get(index + 1).is_some_and(|next| next == "grok")
                {
                    Some(index + 1)
                } else {
                    None
                }
            })
            .max()?;
        let tail = &parts[index + 1..];
        let plugin = tail.first().is_some_and(|part| part == "plugins") && tail.len() >= 3;
        let resource = if plugin { &tail[2..] } else { tail };
        if filename == "skill.md" && tail.iter().any(|part| part == "skills") {
            return Some(FileType::Skill);
        }
        if (tail.len() == 1
            && matches!(
                filename,
                "config.toml"
                    | "managed_config.toml"
                    | "requirements.toml"
                    | "sandbox.toml"
                    | "lsp.json"
            ))
            || (filename.ends_with(".toml")
                && tail
                    .first()
                    .is_some_and(|part| part == "personas" || part == "roles"))
            || (is_json && tail.first().is_some_and(|part| part == "hooks"))
            || (is_json
                && matches!(filename, "plugin.json" | "marketplace.json" | ".lsp.json")
                && tail.first().is_some_and(|part| part == "plugins"))
        {
            return Some(FileType::GrokConfig);
        }
        if is_md && resource.first().is_some_and(|part| part == "agents") {
            return Some(FileType::GrokAgent);
        }
        if is_md && resource.first().is_some_and(|part| part == "rules") {
            return Some(FileType::GrokRule);
        }
        // "A workflow is one `.js` file named after the workflow:
        // `.grok/workflows/<name>.js` at the root of a repository you trust,
        // or `~/.grok/workflows/<name>.js` for every project" (workflows
        // guide). `$GROK_HOME/workflows` reaches here through `native_path`.
        // Only the files directly in the folder, with the exact `.js`
        // extension, are workflows.
        if tail.len() == 2
            && tail[0] == "workflows"
            && path.extension().and_then(|extension| extension.to_str()) == Some("js")
        {
            return Some(FileType::GrokWorkflow);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn omp_config_files_detect_under_every_omp_namespace() {
        for path in [
            // Project-level.
            ".omp/config.yml",
            ".omp/config.yaml",
            ".omp/models.yml",
            ".omp/models.yaml",
            ".omp/keybindings.yml",
            ".omp/mcp.json",
            "packages/api/.omp/config.yml",
            // User-level agent dir.
            "/home/me/.omp/agent/config.yml",
            "/home/me/.omp/agent/models.yml",
            "/home/me/.omp/agent/keybindings.yml",
            "/home/me/.omp/agent/mcp.json",
            // Named profile.
            "/home/me/.omp/profiles/work/agent/config.yml",
            "/home/me/.omp/profiles/work/agent/models.yaml",
            // Plugin and marketplace manifests.
            ".omp-plugin/marketplace.json",
            ".omp-plugin/plugin.json",
            ".omp/plugins/demo/plugin.json",
            ".omp/plugins/demo/marketplace.json",
        ] {
            assert_eq!(detect(Path::new(path)), Some(FileType::OmpConfig), "{path}");
        }
    }

    #[test]
    fn omp_detection_rejects_lookalikes_and_other_clients() {
        for path in [
            ".omp/config.toml",
            ".omp/settings.json",
            ".omp/agent/config.json",
            ".omp/agent/models.json",
            ".omp/mcp.yaml",
            ".ompx/agent/config.yml",
            "omp/agent/config.yml",
            ".pi/agent/config.yml",
            ".omp/agent/skills/review/SKILL.md",
            ".omp/agent/prompts/review.md",
            ".omp/hooks/pre/foo.sh",
            ".omp/themes/dark.json",
            ".omp/plugins/demo/notes.md",
            // Manifests nested under another client's namespace keep
            // their own file type instead of being claimed as OMP.
            ".omp/plugins/demo/.claude-plugin/plugin.json",
            ".omp/plugins/demo/.claude-plugin/marketplace.json",
            ".omp/plugins/demo/.codex-plugin/plugin.json",
        ] {
            assert_ne!(detect(Path::new(path)), Some(FileType::OmpConfig), "{path}");
        }
    }

    #[test]
    fn omp_skills_detect_as_skills() {
        for path in [
            ".omp/skills/review/SKILL.md",
            "/home/me/.omp/agent/skills/review/SKILL.md",
            "/home/me/.omp/profiles/work/agent/skills/review/SKILL.md",
        ] {
            assert_eq!(detect(Path::new(path)), Some(FileType::Skill), "{path}");
        }
    }

    #[test]
    fn omp_agent_dir_files_require_the_agent_root_itself() {
        let agent_root = std::env::temp_dir().join("omp-agent");
        let other_root = std::env::temp_dir().join("other");
        let agent = agent_root.as_os_str();
        for name in ["config.yml", "models.yaml", "keybindings.yml"] {
            let candidate = agent_root.join(name);
            assert!(
                omp_agent_dir_file_with(&candidate, false, Some(agent)),
                "{candidate:?}"
            );
        }
        for candidate in [
            agent_root.join("sub/config.yml"),
            agent_root.join("skills/review/SKILL.md"),
            other_root.join("config.yml"),
        ] {
            assert!(
                !omp_agent_dir_file_with(&candidate, false, Some(agent)),
                "{candidate:?}"
            );
        }
        assert!(!omp_agent_dir_file_with(
            &agent_root.join("config.yml"),
            false,
            None
        ));
        // Empty or relative PI_CODING_AGENT_DIR must never match workspace paths.
        assert!(!omp_agent_dir_file_with(
            Path::new("config.yml"),
            false,
            Some(std::ffi::OsStr::new(""))
        ));
        assert!(!omp_agent_dir_file_with(
            Path::new("rel/config.yml"),
            false,
            Some(std::ffi::OsStr::new("rel"))
        ));
        // `mcp.json` is shared with Pi: only claimed when `PI_CONFIG_DIR`
        // marks the agent dir as OMP.
        assert!(!omp_agent_dir_file_with(
            &agent_root.join("mcp.json"),
            false,
            Some(agent)
        ));
        assert!(omp_agent_dir_file_with(
            &agent_root.join("mcp.json"),
            true,
            Some(agent)
        ));
    }

    #[test]
    fn omp_relocated_agent_skills_require_omp_config_dir_signal() {
        let agent_root = std::env::temp_dir().join("omp-agent");
        let agent = agent_root.as_os_str();
        assert!(omp_relocated_agent_skills_with(
            &agent_root.join("skills/review/SKILL.md"),
            true,
            Some(agent),
        ));
        // Without PI_CONFIG_DIR the Pi check keeps precedence.
        assert!(!omp_relocated_agent_skills_with(
            &agent_root.join("skills/review/SKILL.md"),
            false,
            Some(agent),
        ));
        assert!(!omp_relocated_agent_skills_with(
            &agent_root.join("config.yml"),
            true,
            Some(agent),
        ));
        assert!(!omp_relocated_agent_skills_with(
            &agent_root.join("skills/review/SKILL.md"),
            true,
            None,
        ));
        assert!(!omp_relocated_agent_skills_with(
            Path::new("skills/review/SKILL.md"),
            true,
            Some(std::ffi::OsStr::new("")),
        ));
    }

    #[test]
    fn omp_plugin_manifest_other_files_are_not_detected() {
        assert_eq!(detect(Path::new(".omp-plugin/foo.json")), None);
        assert_eq!(
            detect(Path::new(".omp-plugin/sub/.claude-plugin/plugin.json")),
            None
        );
        assert_eq!(detect(Path::new(".omp-plugin/sub/plugin.json")), None);
        assert_eq!(
            detect(Path::new(".omp-plugin/marketplace.json")),
            Some(FileType::OmpConfig)
        );

        let fs = crate::fs::MockFileSystem::new();
        let root = Path::new("/work/omp-demo");
        fs.add_file(root.join(".omp-plugin/plugin.json"), r#"{"name":"demo"}"#);
        fs.add_file(root.join("skills/review/SKILL.md"), "notes");
        let owner = plugin_owner(&root.join("skills/review/SKILL.md"), &fs, None);
        assert_eq!(owner.map(|(tool, _, _)| tool), Some(Tool::Omp));
    }

    #[test]
    fn grok_workflows_are_the_js_files_directly_in_a_workflows_folder() {
        for path in [
            ".grok/workflows/survey.js",
            "packages/api/.grok/workflows/review-pr.js",
            "/home/me/.grok/workflows/survey.js",
        ] {
            assert_eq!(
                detect(Path::new(path)),
                Some(FileType::GrokWorkflow),
                "{path}"
            );
        }
        for path in [
            // Only the files directly in the folder, with the exact extension.
            ".grok/workflows/lib/helper.js",
            ".grok/workflows/survey.mjs",
            ".grok/workflows/survey.JS",
            ".grok/workflows/survey.rhai",
            ".grok/workflows/survey.json",
            // Not a Grok folder, and not a plugin's folder.
            "workflows/survey.js",
            ".grok/plugins/demo/workflows/survey.js",
            ".grok/survey.js",
        ] {
            assert_ne!(
                detect(Path::new(path)),
                Some(FileType::GrokWorkflow),
                "{path}"
            );
        }
    }

    #[test]
    fn plugin_owner_recognizes_every_antigravity_project_folder() {
        // A plugin.json without `$schema` is Antigravity's when it sits in a
        // plugins folder of `.agents/`, `.agent/`, `_agents/` or `_agent/`.
        for folder in AGY_PROJECT_FOLDERS {
            let fs = crate::fs::MockFileSystem::new();
            let root = Path::new("/work").join(folder).join("plugins/demo");
            fs.add_file(root.join("plugin.json"), r#"{"name":"demo"}"#);
            fs.add_file(root.join("custom/notes.md"), "notes");
            let owner = plugin_owner(&root.join("custom/notes.md"), &fs, None);
            assert_eq!(
                owner.map(|(tool, _, _)| tool),
                Some(Tool::Antigravity),
                "{folder}"
            );
        }
    }

    #[test]
    fn home_overrides_require_exact_absolute_directory_membership() {
        let root = std::env::temp_dir().join("agnix-native-home-test");
        assert_eq!(
            remap_home(
                &root.join("pi/skills/review/SKILL.md"),
                &root.join("pi"),
                Path::new(".pi/agent")
            ),
            Some(Path::new(".pi/agent/skills/review/SKILL.md").to_path_buf())
        );
        assert_eq!(
            remap_home(
                &root.join("piano/settings.json"),
                &root.join("pi"),
                Path::new(".pi/agent")
            ),
            None
        );
        assert_eq!(
            remap_home(
                &root.join("pi/settings.json"),
                Path::new("pi"),
                Path::new(".pi/agent")
            ),
            None
        );
        // $GROK_HOME/workflows/<name>.js is a workflow like ~/.grok/workflows.
        assert_eq!(
            remap_home(
                &root.join("grok-home/workflows/survey.js"),
                &root.join("grok-home"),
                Path::new(".grok")
            ),
            Some(Path::new(".grok/workflows/survey.js").to_path_buf())
        );
        assert_eq!(detect(Path::new("/work/etc/grok/requirements.toml")), None);
        assert_eq!(
            detect(Path::new("/etc/grok/requirements.toml")),
            Some(FileType::GrokConfig)
        );
    }
}
