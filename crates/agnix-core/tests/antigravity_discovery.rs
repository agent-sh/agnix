use agnix_core::fs::{DirEntry, FileMetadata};
use agnix_core::{
    Diagnostic, FileSystem, LintConfig, LintResult, RealFileSystem, ValidatorRegistry,
    validate_content, validate_file, validate_project,
};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

const SKILL: &str = "---\ndescription: Review a change.\n---\nReview the change.\n";

fn write(root: &Path, relative: &str, text: &str) -> PathBuf {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, text).unwrap();
    path
}

fn config(root: &Path) -> LintConfig {
    let mut config = LintConfig::default();
    config.set_tools(vec!["antigravity".to_string()]);
    config.set_root_dir(root.to_path_buf());
    config
}

fn needs_name(diags: &[Diagnostic]) -> bool {
    diags.iter().any(|d| d.rule == "AS-002")
}

#[test]
fn excluded_manifest_candidates_keep_their_generic_checks() {
    let repo = tempfile::tempdir().unwrap();
    let root = repo.path();
    let config = config(root);
    let hidden = write(root, "team/hidden/SKILL.md", SKILL);
    let again = write(root, "team/again/SKILL.md", SKILL);
    let other = write(root, "other/hidden/SKILL.md", SKILL);
    write(
        root,
        ".agent/skills.json",
        r#"{"entries":[{"path":"team"}],"exclude":["hidden"]}"#,
    );
    let registry = ValidatorRegistry::with_defaults();
    assert!(needs_name(&validate_content(
        &hidden, SKILL, &config, &registry
    )));
    assert!(!needs_name(&validate_content(
        &other, SKILL, &config, &registry
    )));

    write(root, "collection.json", r#"{"entries":[{"path":"team"}]}"#);
    write(
        root,
        ".agent/skills.json",
        r#"{"inherits":[{"path":"collection.json","include_only":["again"]},{"path":"collection.json","exclude":["again","hidden"]}]}"#,
    );
    assert!(needs_name(&validate_content(
        &hidden, SKILL, &config, &registry
    )));
    assert!(!needs_name(&validate_content(
        &again, SKILL, &config, &registry
    )));
    write(
        root,
        ".agents/skills.json",
        r#"{"entries":[{"path":"team/hidden"}]}"#,
    );
    assert!(!needs_name(&validate_content(
        &hidden, SKILL, &config, &registry
    )));
}

#[test]
fn equivalent_paths_and_an_independent_implicit_root_keep_their_owner() {
    let repo = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = repo.path();
    let name = root.file_name().unwrap();
    write(
        root,
        ".antigravity-plugin/plugin.json",
        r#"{"name":"outer"}"#,
    );
    let implicit = write(root, ".agent/skills/outer/SKILL.md", SKILL);
    write(
        root,
        ".agents/plugins/review/plugin.json",
        r#"{"name":"review"}"#,
    );
    write(root, ".agents/plugins/review/skills/demo/SKILL.md", SKILL);
    let config = config(root);
    let relative = Path::new(".").join(name).join(".agents/plugins/review");
    let paths = [
        relative.join("skills/demo/SKILL.md"),
        relative.join("skills/../skills/demo/SKILL.md"),
        implicit.clone(),
    ];
    for p in paths {
        let result = validate_file(&p, &config).unwrap();
        assert!(result.is_success(), "{p:?}: {result:?}");
        assert!(!needs_name(&result.into_diagnostics()), "{p:?}");
    }
    write(
        root,
        ".agent/skills.json",
        r#"{"entries":[{"path":".agent/skills"}],"exclude":["outer"]}"#,
    );
    assert!(!needs_name(
        &validate_file(&implicit, &config)
            .unwrap()
            .into_diagnostics()
    ));
    let unregistered = write(root, "docs/unregistered/SKILL.md", SKILL);
    assert!(needs_name(
        &validate_file(&unregistered, &config)
            .unwrap()
            .into_diagnostics()
    ));
}

#[derive(Debug)]
struct CountingFs {
    package: PathBuf,
    scans: AtomicUsize,
}

impl FileSystem for CountingFs {
    fn exists(&self, p: &Path) -> bool {
        RealFileSystem.exists(p)
    }
    fn is_file(&self, p: &Path) -> bool {
        RealFileSystem.is_file(p)
    }
    fn is_dir(&self, p: &Path) -> bool {
        RealFileSystem.is_dir(p)
    }
    fn is_symlink(&self, p: &Path) -> bool {
        RealFileSystem.is_symlink(p)
    }
    fn metadata(&self, p: &Path) -> io::Result<FileMetadata> {
        RealFileSystem.metadata(p)
    }
    fn symlink_metadata(&self, p: &Path) -> io::Result<FileMetadata> {
        RealFileSystem.symlink_metadata(p)
    }
    fn read_to_string(&self, p: &Path) -> LintResult<String> {
        RealFileSystem.read_to_string(p)
    }
    fn write(&self, p: &Path, text: &str) -> LintResult<()> {
        RealFileSystem.write(p, text)
    }
    fn canonicalize(&self, p: &Path) -> io::Result<PathBuf> {
        RealFileSystem.canonicalize(p)
    }
    fn read_dir(&self, p: &Path) -> io::Result<Vec<DirEntry>> {
        if p == self.package || std::fs::canonicalize(p).is_ok_and(|dir| dir == self.package) {
            self.scans.fetch_add(1, Ordering::Relaxed);
        }
        RealFileSystem.read_dir(p)
    }
}

#[test]
fn a_version_collection_is_scanned_once_per_validation_snapshot() {
    let repo = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = repo.path();
    let package = root.join("package");
    fs::create_dir(&package).unwrap();
    let fs = Arc::new(CountingFs {
        // The directory walker canonicalizes roots. Windows adds a verbatim
        // prefix to this path, so compare file identities in a single form.
        package: package.canonicalize().unwrap(),
        scans: AtomicUsize::new(0),
    });
    let mut config = config(root);
    config.set_fs(fs.clone());
    write(
        root,
        ".agent/skills.json",
        r#"{"entries":[{"path":"package"}]}"#,
    );
    for i in 1..=16 {
        write(root, &format!("package/1.0.{i}/SKILL.md"), SKILL);
    }
    let old = root.join("package/1.0.1/SKILL.md");
    let registry = ValidatorRegistry::with_defaults();
    let outcome = validate_project(root, &config).unwrap();
    let old_walk_path = old.canonicalize().unwrap();
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|d| d.file == old_walk_path && d.rule == "AS-002"),
        "missing {old_walk_path:?} in {:?}",
        outcome.diagnostics
    );
    assert_eq!(
        fs.scans.swap(0, Ordering::Relaxed),
        1,
        "one collection scan for the entire project"
    );
    assert!(needs_name(&validate_content(
        &old, SKILL, &config, &registry
    )));
    assert_eq!(
        fs.scans.swap(0, Ordering::Relaxed),
        1,
        "all editor validators share the scan"
    );
    write(root, "package/channels.json", r#"{"stable":"1.0.1"}"#);
    assert!(!needs_name(&validate_content(
        &old, SKILL, &config, &registry
    )));
    assert_eq!(
        fs.scans.swap(0, Ordering::Relaxed),
        1,
        "a later editor request sees the new stable channel"
    );
    let batch = config.for_validation_run();
    let relative = Path::new(".")
        .join(root.file_name().unwrap())
        .join("package/1.0.1/SKILL.md");
    for path in [old.as_path(), relative.as_path()] {
        assert!(!needs_name(
            &validate_file(path, &batch).unwrap().into_diagnostics()
        ));
    }
    assert_eq!(
        fs.scans.swap(0, Ordering::Relaxed),
        1,
        "a file batch reuses one selection for equivalent paths"
    );
    config.tool_versions_mut().antigravity = Some("1.5.20".into());
    validate_project(root, &config).unwrap();
    assert_eq!(
        fs.scans.load(Ordering::Relaxed),
        0,
        "older pins need no version scan"
    );
}
