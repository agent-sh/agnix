//! Local resource declarations. Resolves metadata only; never loads code.
use super::{FileType, Tool, plugin_owner, small_json};
use crate::fs::FileSystem;
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    path::{Component, Path, PathBuf},
    sync::{Arc, Mutex, OnceLock},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Resource {
    PiPrompt,
    PiTheme,
    PiSkill,
    AntigravityRule,
    AntigravitySkill,
    /// An authored skill excluded from Antigravity's discovery. Other clients may still read it.
    InactiveAntigravitySkill,
    GrokAgent,
    GrokSkill,
    GrokHooks,
    GrokMcp,
    GrokLsp,
}
impl Resource {
    pub(crate) fn file_type(self) -> FileType {
        match self {
            Self::PiPrompt => FileType::PiPrompt,
            Self::PiTheme => FileType::PiConfig,
            Self::PiSkill => FileType::Skill,
            Self::AntigravityRule => FileType::AntigravityRule,
            Self::AntigravitySkill | Self::InactiveAntigravitySkill | Self::GrokSkill => {
                FileType::Skill
            }
            Self::GrokAgent => FileType::GrokAgent,
            Self::GrokHooks | Self::GrokMcp | Self::GrokLsp => FileType::GrokConfig,
        }
    }
}

fn normalized(path: &Path) -> PathBuf {
    let mut result = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir if result.file_name().is_some_and(|name| name != "..") => {
                result.pop();
            }
            _ => result.push(part.as_os_str()),
        }
    }
    result
}

fn target(base: &Path, value: &str) -> PathBuf {
    if let Some(tail) = value.strip_prefix("~/") {
        if let Some(home) = super::home_dir() {
            return normalized(&home.join(tail));
        }
    }
    normalized(&base.join(value))
}

fn exact(path: &Path, base: &Path, value: &str) -> bool {
    normalized(path) == target(base, value)
        || (path.file_name().and_then(|name| name.to_str()) == Some("SKILL.md")
            && path
                .parent()
                .is_some_and(|parent| normalized(parent) == target(base, value)))
}
fn pattern(path: &Path, base: &Path, value: &str) -> bool {
    let pattern = target(base, value).to_string_lossy().replace('\\', "/");
    glob::Pattern::new(&pattern).ok().is_some_and(|pattern| {
        pattern.matches_path_with(
            &normalized(path),
            glob::MatchOptions {
                require_literal_separator: true,
                require_literal_leading_dot: true,
                case_sensitive: true,
            },
        )
    })
}

fn override_pattern(path: &Path, base: &Path, value: &str) -> bool {
    let matches_name = |path: &Path| {
        path.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| {
                glob::Pattern::new(value)
                    .ok()
                    .is_some_and(|pattern| pattern.matches(name))
            })
    };
    pattern(path, base, value)
        || matches_name(path)
        || (path.file_name().and_then(|name| name.to_str()) == Some("SKILL.md")
            && path
                .parent()
                .is_some_and(|parent| pattern(parent, base, value) || matches_name(parent)))
}

fn pi_skill_in_directory(path: &Path, root: &Path, fs: &dyn FileSystem) -> bool {
    let Some(parent) = path.parent() else {
        return false;
    };
    // The first SKILL.md terminates traversal of that skill subtree. Plain
    // Markdown files are collected only at the explicitly declared root.
    if path.file_name().and_then(|name| name.to_str()) != Some("SKILL.md") {
        return parent == root && !fs.is_file(&root.join("SKILL.md"));
    }
    !parent
        .ancestors()
        .skip(1)
        .take_while(|ancestor| ancestor.starts_with(root))
        .any(|ancestor| fs.is_file(&ancestor.join("SKILL.md")))
}
fn member(path: &Path, base: &Path, value: &str, fs: &dyn FileSystem) -> bool {
    let root = target(base, value);
    let path = normalized(path);
    path == root || (fs.is_dir(&root) && path.starts_with(&root))
}

fn pi_entries(
    path: &Path,
    base: &Path,
    entries: &[Value],
    manifest: bool,
    fs: &dyn FileSystem,
    skill: bool,
) -> bool {
    let entries: Vec<&str> = entries.iter().filter_map(Value::as_str).collect();
    let glob = |s: &str| s.contains('*') || s.contains('?');
    let discovered = entries.iter().any(|entry| {
        !entry.starts_with(['!', '+', '-'])
            && if glob(entry) {
                manifest
                    && (pattern(path, base, entry)
                        || path.ancestors().skip(1).any(|parent| {
                            fs.is_dir(parent)
                                && pattern(parent, base, entry)
                                && (!skill || pi_skill_in_directory(path, parent, fs))
                        }))
            } else {
                member(path, base, entry, fs)
                    && (!skill
                        || !fs.is_dir(&target(base, entry))
                        || pi_skill_in_directory(path, &target(base, entry), fs))
            }
    });
    if !discovered {
        return false;
    }
    let includes: Vec<&&str> = entries
        .iter()
        .filter(|entry| !entry.starts_with(['!', '+', '-']) && glob(entry))
        .collect();
    let mut enabled = manifest
        || includes.is_empty()
        || includes
            .iter()
            .any(|entry| override_pattern(path, base, entry));
    if entries.iter().any(|entry| {
        entry
            .strip_prefix('!')
            .is_some_and(|value| override_pattern(path, base, value))
    }) {
        enabled = false;
    }
    if entries.iter().any(|entry| {
        entry
            .strip_prefix('+')
            .is_some_and(|value| exact(path, base, value))
    }) {
        enabled = true;
    }
    if entries.iter().any(|entry| {
        entry
            .strip_prefix('-')
            .is_some_and(|value| exact(path, base, value))
    }) {
        enabled = false;
    }
    enabled
}

/// Whether a package's `pi` object lists any resources. Since v1.5.0 a `pi`
/// object holding only metadata (`changelogPath`, gallery `image`/`video`)
/// keeps directory auto-discovery: "Packages whose `pi` object holds only
/// metadata ... still use directory auto-discovery" (package-manager.ts).
fn pi_lists_resources(value: &Value) -> bool {
    ["extensions", "skills", "prompts", "themes"]
        .iter()
        .any(|key| {
            value
                .get(*key)
                .and_then(Value::as_array)
                .is_some_and(|items| items.iter().all(Value::is_string))
        })
}

fn pi_resource(
    path: &Path,
    base: &Path,
    value: &Value,
    manifest: bool,
    fs: &dyn FileSystem,
) -> Option<Resource> {
    let extension = path.extension().and_then(|value| value.to_str());
    for (kind, resource) in [
        ("prompts", Resource::PiPrompt),
        ("themes", Resource::PiTheme),
        ("skills", Resource::PiSkill),
    ] {
        if (kind == "themes" && extension != Some("json"))
            || (kind != "themes" && extension != Some("md"))
        {
            continue;
        }
        // A package manifest keeps a resource list only when every entry is a
        // string (Pi's readPiManifest drops the rest).
        let declared = value
            .get(kind)
            .and_then(Value::as_array)
            .filter(|items| !manifest || items.iter().all(Value::is_string));
        if let Some(entries) = declared {
            if pi_entries(path, base, entries, manifest, fs, kind == "skills") {
                return Some(resource);
            }
        } else if manifest
            && !pi_lists_resources(value)
            && member(path, base, kind, fs)
            && (kind != "skills" || pi_skill_in_directory(path, &base.join(kind), fs))
        {
            return Some(resource);
        }
    }
    None
}

/// Where a discovery manifest's relative paths start (customization
/// discovery, "Paths and patterns"). In a project's manifest: "relative paths
/// start at the folder that contains the `.agents/` folder ... If a relative
/// path doesn't exist there, Antigravity tries it from the repository root."
/// In a personal manifest: "relative paths in `entries` start at
/// `~/.gemini/config/`."
fn manifest_bases(registry: &Path, fs: &dyn FileSystem) -> Vec<PathBuf> {
    let folder = normalized(registry.parent().unwrap_or_else(|| Path::new(".")));
    let project = folder
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| super::AGY_PROJECT_FOLDERS.contains(&name));
    if !project {
        return vec![folder];
    }
    let owner = folder
        .parent()
        .map_or_else(|| folder.clone(), Path::to_path_buf);
    let mut bases = vec![owner.clone()];
    if let Some(repo) = owner.ancestors().find(|dir| fs.exists(&dir.join(".git"))) {
        if repo != owner {
            bases.push(repo.to_path_buf());
        }
    }
    bases
}

/// A manifest `path` resolved against the first base where it exists, else
/// the first base. "Antigravity doesn't expand `~`", so `~/x` stays relative.
fn manifest_path(bases: &[PathBuf], value: &str, fs: &dyn FileSystem) -> PathBuf {
    let candidates: Vec<PathBuf> = bases
        .iter()
        .map(|base| normalized(&base.join(value)))
        .collect();
    candidates
        .iter()
        .find(|candidate| fs.exists(candidate))
        .unwrap_or(&candidates[0])
        .clone()
}

/// An `include_only` or `exclude` item names a rule "by name or by relative
/// path": "A file name, with or without `.md`" or "A relative path for nested
/// items". "Wildcards aren't supported".
fn manifest_item(relative: &Path, item: &str) -> bool {
    let item = normalized(Path::new(item.trim_end_matches('/')));
    relative == item || relative.with_extension("") == item
}

/// Walk local discovery manifests within the same aggregate read limit as a single input.
fn any_manifest_entry(
    registry: &Path,
    fs: &dyn FileSystem,
    skill_dir: Option<&Path>,
    mut matches: impl FnMut(&Path, &Path, &Value, &Value, bool) -> bool,
) -> bool {
    if !fs.is_file(registry) {
        return false;
    }
    let mut pending = vec![(registry.to_path_buf(), true)];
    let initial = manifest_bases(registry, fs);
    let mut visited = HashMap::new();
    let mut bytes = 0u64;
    while let Some((registry, inherited)) = pending.pop() {
        let identity = fs
            .canonicalize(&registry)
            .unwrap_or_else(|_| normalized(&registry));
        // A second inheritance edge can admit an item an earlier edge excluded.
        match visited.entry(identity) {
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(inherited);
                let Ok(metadata) = fs.symlink_metadata(&registry) else {
                    continue;
                };
                bytes = bytes.saturating_add(metadata.len);
                if bytes > crate::file_utils::DEFAULT_MAX_FILE_SIZE {
                    break;
                }
            }
            std::collections::hash_map::Entry::Occupied(mut entry)
                if inherited && !*entry.get() =>
            {
                entry.insert(true);
            }
            _ => continue,
        }
        let Some(manifest) = small_json(&registry, fs) else {
            continue;
        };
        // Inheritance inside the same skill collection retains its original
        // base. A separately rooted manifest supplies its own base.
        let bases = if skill_dir.is_some() && registry.starts_with(&initial[0]) {
            initial.clone()
        } else {
            manifest_bases(&registry, fs)
        };
        let eligible =
            inherited && skill_dir.is_none_or(|dir| !skill_in_filter(dir, manifest.get("exclude")));
        if let Some(inherits) = manifest.get("inherits").and_then(Value::as_array) {
            pending.extend(inherits.iter().filter_map(|inherit| {
                let path = inherit.get("path")?.as_str()?;
                let include = eligible
                    && skill_dir.is_none_or(|dir| {
                        (!inherit.get("include_only").is_some_and(Value::is_array)
                            || skill_in_filter(dir, inherit.get("include_only")))
                            && !skill_in_filter(dir, inherit.get("exclude"))
                    });
                Some((manifest_path(&bases, path, fs), include))
            }));
        }
        for entry in manifest
            .get("entries")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(value) = entry.get("path").and_then(Value::as_str) else {
                continue;
            };
            let root = manifest_path(&bases, value, fs);
            if matches(&root, &bases[0], entry, &manifest, eligible) {
                return true;
            }
        }
    }
    false
}

fn rule_hidden(relative: &Path, list: Option<&Value>) -> bool {
    let name = relative.file_name().map(Path::new);
    list.and_then(Value::as_array).is_some_and(|items| {
        items.iter().filter_map(Value::as_str).any(|item| {
            manifest_item(relative, item)
                || name.is_some_and(|name| manifest_item(name, item))
                || relative.starts_with(normalized(Path::new(item.trim_end_matches('/'))))
        })
    })
}

/// Rules are scanned one level deep unless named explicitly in `include_only`.
fn registry_owns(path: &Path, registry: &Path, fs: &dyn FileSystem) -> bool {
    let file = normalized(path);
    any_manifest_entry(registry, fs, None, |root, _, entry, manifest, _| {
        let relative = if fs.is_dir(root) {
            file.strip_prefix(root).ok()
        } else if file == root {
            root.file_name().map(Path::new)
        } else {
            None
        };
        relative.is_some_and(|relative| {
            entry
                .get("include_only")
                .and_then(Value::as_array)
                .map_or_else(
                    || relative.components().count() == 1,
                    |items| {
                        items
                            .iter()
                            .filter_map(Value::as_str)
                            .any(|item| manifest_item(relative, item))
                    },
                )
                && !rule_hidden(relative, entry.get("exclude"))
                && !rule_hidden(relative, manifest.get("exclude"))
        })
    })
}

/// The CLI also accepts v/V prefixes, short versions, leading zeroes and
/// more than three numeric components. Build metadata does not affect precedence.
fn skill_version(name: &str) -> Option<(Vec<u64>, semver::Prerelease)> {
    let name = name.strip_prefix(['v', 'V']).unwrap_or(name);
    let name = name.split_once('+').map_or(name, |(version, _)| version);
    let (core, suffix) = name.split_once('-').unwrap_or((name, ""));
    let mut parts: Vec<u64> = core
        .split('.')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    while parts.last() == Some(&0) {
        parts.pop();
    }
    Some((parts, semver::Prerelease::new(suffix).ok()?))
}

/// Antigravity 1.5.21 selects one child when an explicitly scanned package
/// contains only version-named skills. A non-version skill makes it an ordinary
/// collection. Other files and directories without a SKILL.md are immaterial.
fn select_version(package: &Path, fs: &dyn FileSystem) -> VersionSelection {
    let Ok(entries) = fs.read_dir(package) else {
        return VersionSelection::All;
    };
    let mut candidates = Vec::new();
    for entry in entries {
        if entry.metadata.is_symlink && fs.is_file(&entry.path.join("SKILL.md")) {
            return VersionSelection::All;
        }
        if !entry.metadata.is_dir || !fs.is_file(&entry.path.join("SKILL.md")) {
            continue;
        }
        let Some(version) = entry
            .path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(skill_version)
        else {
            return VersionSelection::All;
        };
        candidates.push((entry.path, version));
    }
    // These files can supply channel labels too. Preserve validation of every
    // candidate when an additional source could change which version wins.
    if fs.is_file(&package.join("BUILD"))
        || fs.is_file(&package.join("BUILD.bazel"))
        || candidates
            .iter()
            .any(|(dir, _)| fs.is_file(&dir.join("metadata.textproto")))
    {
        return VersionSelection::All;
    }
    let channel_file = package.join("channels.json");
    let channels = match fs.symlink_metadata(&channel_file) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Ok(metadata) => {
            let source = if metadata.is_symlink {
                let (Ok(root), Ok(target)) =
                    (fs.canonicalize(package), fs.canonicalize(&channel_file))
                else {
                    return VersionSelection::All;
                };
                if !target.starts_with(root) {
                    return VersionSelection::All;
                }
                target
            } else {
                channel_file
            };
            let Some(mapping) = small_json(&source, fs) else {
                return VersionSelection::All;
            };
            Some(mapping)
        }
        Err(_) => return VersionSelection::All,
    };
    if let Some(stable) = channels
        .as_ref()
        .and_then(|channels| channels.get("stable"))
        .and_then(Value::as_str)
        && let Some((dir, _)) = candidates
            .iter()
            .find(|(dir, _)| dir.file_name().and_then(|name| name.to_str()) == Some(stable))
    {
        return VersionSelection::Selected(dir.clone());
    }
    // The CLI reads directory entries in lexical order. On equal precedence
    // the first spelling wins (for example 1.0 before 1.0.0 and v1).
    candidates
        .into_iter()
        .max_by(|(left, a), (right, b)| a.cmp(b).then_with(|| right.cmp(left)))
        .map_or(VersionSelection::Empty, |(dir, _)| {
            VersionSelection::Selected(dir)
        })
}

enum VersionSelection {
    All,
    Selected(PathBuf),
    Empty,
}

impl VersionSelection {
    fn includes(&self, dir: &Path) -> bool {
        match self {
            Self::All => true,
            // Both are immediate children of the same collection. The caller
            // may have reached it by an absolute path or a relative alias.
            Self::Selected(winner) => winner.file_name() == dir.file_name(),
            Self::Empty => false,
        }
    }
}

/// Shared only within one validation run. Each package has its own cell so
/// parallel validators read it once and different packages can scan concurrently.
#[derive(Default)]
pub(crate) struct SkillVersionCache(Mutex<HashMap<PathBuf, Arc<OnceLock<VersionSelection>>>>);

impl SkillVersionCache {
    fn includes(&self, dir: &Path, package: &Path, fs: &dyn FileSystem) -> bool {
        let identity = fs
            .canonicalize(package)
            .unwrap_or_else(|_| package.to_path_buf());
        let cell = self
            .0
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .entry(identity)
            .or_default()
            .clone();
        cell.get_or_init(|| select_version(package, fs))
            .includes(dir)
    }
}

#[derive(Clone, Copy)]
enum SkillVersions<'a> {
    All,
    Selected(Option<&'a SkillVersionCache>),
}

impl SkillVersions<'_> {
    fn includes(self, dir: &Path, base: &Path, fs: &dyn FileSystem) -> bool {
        match self {
            Self::All => true,
            Self::Selected(None) => select_version(base, fs).includes(dir),
            Self::Selected(Some(cache)) => cache.includes(dir, base, fs),
        }
    }
}

fn skill_in_filter(dir: &Path, list: Option<&Value>) -> bool {
    list.and_then(Value::as_array).is_some_and(|items| {
        items
            .iter()
            .filter_map(Value::as_str)
            .any(|name| dir.ends_with(normalized(Path::new(name))))
    })
}

fn skill_list_contains(list: Option<&Value>, relative: &Path) -> bool {
    list.and_then(Value::as_array).is_some_and(|items| {
        items.iter().filter_map(Value::as_str).any(|name| {
            let name = normalized(Path::new(name));
            relative == name || relative.starts_with(&name)
        })
    })
}

/// A workspace or personal skill at this depth loads independently of plugins
/// and discovery manifests. An exclusion in one registration cannot hide it.
fn implicit_antigravity_skill(path: &Path) -> bool {
    let Some(skills) = path.parent().and_then(Path::parent) else {
        return false;
    };
    if skills.file_name().is_none_or(|name| name != "skills") {
        return false;
    }
    let Some(owner) = skills.parent() else {
        return false;
    };
    owner
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| super::AGY_PROJECT_FOLDERS.contains(&name))
        || owner.ends_with(".gemini/config")
        || owner.ends_with(".gemini/antigravity-cli")
        || super::home_dir().is_some_and(|home| owner == home.join(".gemini"))
}

/// The configured path can be a SKILL.md, its parent, or a directory of skills.
/// An include_only entry selects named child directories before version selection.
fn skill_entry(
    file: &Path,
    base: &Path,
    project: &Path,
    entry: &Value,
    manifest: &Value,
    versions: SkillVersions<'_>,
    fs: &dyn FileSystem,
) -> Option<Resource> {
    // A system alias for a project's parent (or a Windows verbatim path) can
    // give the manifest and the CLI different spellings of the project root.
    // Resolve only that common root. A symlink inside the project is a distinct
    // resource name, so preserve the remainder of each path lexically.
    let cwd = std::env::current_dir().ok();
    let absolute = |path: &Path| {
        if path.is_absolute() {
            normalized(path)
        } else if let Some(dir) = &cwd {
            normalized(&dir.join(path))
        } else {
            normalized(path)
        }
    };
    let file_path = absolute(file);
    let base_path = absolute(base);
    let relative = if let Ok(rel) = file_path.strip_prefix(&base_path) {
        rel.to_path_buf()
    } else {
        let project_path = absolute(project);
        // A manifest may declare a sibling collection (or an external path).
        // Use that collection as the anchor when it is outside this project.
        // Inside the project the anchor stays at the project boundary: an alias
        // beneath it must remain visible in the lexical suffix.
        let physical_project = fs.canonicalize(&project_path).ok()?;
        let physical_base = fs.canonicalize(&base_path).ok()?;
        let anchor = if base_path.starts_with(&project_path)
            || physical_base.starts_with(&physical_project)
        {
            &project_path
        } else {
            &base_path
        };
        let canonical_root = fs.canonicalize(anchor).ok()?;
        let root_parent = anchor.parent().and_then(|dir| fs.canonicalize(dir).ok());
        let under_root = |path: &Path| {
            // Prefer the outer project spelling. Following a link back to the
            // root inside the project must retain that link in the resource name.
            let ancestors: Vec<_> = path.ancestors().collect();
            let root = ancestors.into_iter().rev().find(|ancestor| {
                ancestor.file_name() == anchor.file_name()
                    && ancestor.parent().and_then(|dir| fs.canonicalize(dir).ok()) == root_parent
                    && fs.canonicalize(ancestor).ok().as_ref() == Some(&canonical_root)
            })?;
            path.strip_prefix(root).ok().map(Path::to_path_buf)
        };
        under_root(&file_path)?
            .strip_prefix(under_root(&base_path)?)
            .ok()?
            .to_path_buf()
    };
    let dir = file_path.parent()?;
    let direct = relative.as_os_str().is_empty() || relative == Path::new("SKILL.md");
    let relative = if direct {
        dir.file_name().map(Path::new)?
    } else {
        relative.parent()?
    };
    let include = entry.get("include_only").and_then(Value::as_array);
    let selected = if let Some(items) = include {
        items
            .iter()
            .filter_map(Value::as_str)
            .any(|item| relative == normalized(Path::new(item)))
    } else if direct {
        true
    } else {
        relative.components().count() == 1
            && !fs.is_file(&base.join("SKILL.md"))
            && versions.includes(dir, base, fs)
    };
    Some(
        if selected
            && !skill_list_contains(entry.get("exclude"), relative)
            && !skill_list_contains(manifest.get("exclude"), relative)
        {
            Resource::AntigravitySkill
        } else {
            Resource::InactiveAntigravitySkill
        },
    )
}

/// Resolve the owning client at the configured CLI version. File type is
/// always Skill for a canonical SKILL.md, including inactive authored copies.
pub(crate) fn configured_skill_resource(
    path: &Path,
    config: &crate::config::LintConfig,
) -> Option<Resource> {
    configured_resource(path, config, config.root_dir().map(|p| p.as_path()))
}

/// Whether the configured Antigravity CLI is at least `floor`. A project
/// without a pin is checked against the latest release. So is a pin that
/// does not name one release but can name one at or above the floor: a
/// release line that reaches it (`1.5`, `1`) or a string that is not a
/// version (`latest`). A line that ended before the floor (`1.4`) is older.
pub(crate) fn antigravity_at_least(config: &crate::config::LintConfig, floor: &[u64]) -> bool {
    let Some(pin) = config.tool_versions().antigravity.as_deref() else {
        return true;
    };
    let pin = pin.trim();
    let core = pin.strip_prefix(['v', 'V']).unwrap_or(pin);
    let core = core.split(['-', '+']).next().unwrap_or(core);
    let parts: Option<Vec<u64>> = core.split('.').map(|part| part.parse().ok()).collect();
    match parts {
        None => true,
        Some(parts) if parts.len() < 3 => {
            parts.as_slice() >= &floor[..parts.len().min(floor.len())]
        }
        Some(_) => {
            // `skill_version` drops trailing zeroes, so the floor does too.
            let mut floor = floor.to_vec();
            while floor.last() == Some(&0) {
                floor.pop();
            }
            skill_version(pin).is_none_or(|version| version >= (floor, semver::Prerelease::EMPTY))
        }
    }
}

pub(super) fn configured_resource(
    path: &Path,
    config: &crate::config::LintConfig,
    project_root: Option<&Path>,
) -> Option<Resource> {
    let versioned = antigravity_at_least(config, &[1, 5, 21]);
    resource_owner_at_version(
        path,
        config.fs().as_ref(),
        super::selected(config),
        project_root,
        config.config_path().and_then(Path::parent),
        if versioned {
            SkillVersions::Selected(config.skill_version_cache())
        } else {
            SkillVersions::All
        },
    )
}

pub(crate) fn resource_owner(
    path: &Path,
    fs: &dyn FileSystem,
    scope: Option<Tool>,
    project_root: Option<&Path>,
) -> Option<Resource> {
    resource_owner_at_version(
        path,
        fs,
        scope,
        project_root,
        None,
        SkillVersions::Selected(None),
    )
}

fn resource_owner_at_version(
    path: &Path,
    fs: &dyn FileSystem,
    scope: Option<Tool>,
    project_root: Option<&Path>,
    config_root: Option<&Path>,
    versions: SkillVersions<'_>,
) -> Option<Resource> {
    let file = normalized(path);
    let path = file.as_path();
    let skill = path.file_name().and_then(|name| name.to_str()) == Some("SKILL.md");
    let mut skill_registries = Vec::new();
    let mut inactive = false;
    if let Some((tool, root, manifest)) = plugin_owner(path, fs, scope) {
        if tool == Tool::Pi {
            if let Some(resource) = pi_resource(
                path,
                &root,
                manifest.get("pi").unwrap_or(&Value::Null),
                true,
                fs,
            ) {
                return Some(resource);
            }
        } else if tool == Tool::Antigravity && skill {
            inactive = true;
            skill_registries.push(root.join("skills.json"));
            let declared = manifest.get("skills");
            let custom = declared.and_then(Value::as_str).into_iter().chain(
                declared
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str),
            );
            // The conventional skills folder still loads alongside declared components.
            for component in std::iter::once("skills").chain(custom) {
                if skill_entry(
                    path,
                    &target(&root, component),
                    &root,
                    &Value::Null,
                    &Value::Null,
                    versions,
                    fs,
                ) == Some(Resource::AntigravitySkill)
                {
                    return Some(Resource::AntigravitySkill);
                }
            }
        } else if tool == Tool::Grok {
            for (field, fallback, resource) in [
                ("agents", "agents", Resource::GrokAgent),
                ("skills", "skills", Resource::GrokSkill),
                ("hooks", "hooks/hooks.json", Resource::GrokHooks),
                ("mcpServers", ".mcp.json", Resource::GrokMcp),
                ("lspServers", ".lsp.json", Resource::GrokLsp),
            ] {
                let paths: Vec<&str> = match manifest.get(field) {
                    Some(Value::String(value)) => vec![value],
                    Some(Value::Array(values)) => values.iter().filter_map(Value::as_str).collect(),
                    None => vec![fallback],
                    _ => Vec::new(),
                };
                for value in paths {
                    let declared = target(&root, value);
                    let contained = fs
                        .canonicalize(&declared)
                        .unwrap_or_else(|_| declared.clone())
                        .starts_with(fs.canonicalize(&root).unwrap_or_else(|_| normalized(&root)));
                    let agent = resource != Resource::GrokAgent
                        || path.extension().and_then(|extension| extension.to_str()) == Some("md");
                    let component_file = !matches!(
                        resource,
                        Resource::GrokHooks | Resource::GrokMcp | Resource::GrokLsp
                    ) || normalized(path) == declared;
                    if contained
                        && agent
                        && component_file
                        && member(path, &root, value, fs)
                        && (resource != Resource::GrokSkill || skill)
                    {
                        return Some(resource);
                    }
                }
            }
        }
    }
    if !matches!(
        path.extension().and_then(|value| value.to_str()),
        Some("md" | "json")
    ) {
        return None;
    }
    let mut roots: Vec<PathBuf> = path
        .parent()
        .into_iter()
        .flat_map(Path::ancestors)
        .map(Path::to_path_buf)
        .collect();
    roots.extend(project_root.map(Path::to_path_buf));
    // An explicitly selected config can govern files in a sibling directory.
    // Its manifests identify which of those external collections it registered.
    if config_root != project_root {
        roots.extend(config_root.map(Path::to_path_buf));
    }
    if let Some(home) = super::home_dir() {
        roots.push(home);
    }
    let mut settings = Vec::new();
    let mut registries = Vec::new();
    for root in roots {
        settings.extend([
            root.join(".pi/settings.json"),
            root.join(".pi/agent/settings.json"),
        ]);
        registries.extend(
            super::AGY_PROJECT_FOLDERS
                .iter()
                .map(|folder| root.join(folder).join("rules.json")),
        );
        registries.push(root.join(".gemini/config/rules.json"));
        if skill {
            skill_registries.extend(
                super::AGY_PROJECT_FOLDERS
                    .iter()
                    .map(|folder| root.join(folder).join("skills.json")),
            );
            skill_registries.push(root.join(".gemini/config/skills.json"));
        }
    }
    if let Some(home) = std::env::var_os("PI_CODING_AGENT_DIR") {
        settings.push(PathBuf::from(home).join("settings.json"));
    }
    let mut visited = HashSet::new();
    for settings in settings {
        if !visited.insert(settings.clone()) {
            continue;
        }
        let Some(value) = small_json(&settings, fs) else {
            continue;
        };
        let base = settings.parent().unwrap_or_else(|| Path::new("."));
        if let Some(resource) = pi_resource(path, base, &value, false, fs) {
            return Some(resource);
        }
    }
    if path.extension().and_then(|value| value.to_str()) == Some("md")
        && registries
            .iter()
            .any(|registry| registry_owns(path, registry, fs))
    {
        return Some(Resource::AntigravityRule);
    }
    visited.clear();
    for registry in skill_registries {
        if visited.insert(registry.clone())
            && any_manifest_entry(
                &registry,
                fs,
                path.parent(),
                |base, project, entry, manifest, eligible| {
                    let selection = if eligible {
                        versions
                    } else {
                        SkillVersions::All
                    };
                    match skill_entry(path, base, project, entry, manifest, selection, fs) {
                        Some(Resource::AntigravitySkill) if eligible => true,
                        Some(Resource::AntigravitySkill | Resource::InactiveAntigravitySkill) => {
                            inactive = true;
                            false
                        }
                        _ => false,
                    }
                },
            )
        {
            return Some(Resource::AntigravitySkill);
        }
    }
    inactive.then(|| {
        if implicit_antigravity_skill(path) {
            Resource::AntigravitySkill
        } else {
            Resource::InactiveAntigravitySkill
        }
    })
}
