//! Kiro reviewer rule files (KR-RV-002 to KR-RV-007).
//!
//! Kiro reviewer (Preview, Kiro CLI 3.8.1) reads `REVIEW_RULES.yaml` at the
//! repository root: "Add a `REVIEW.md` file at the root of your repository
//! with guidance in your own words, and a `REVIEW_RULES.yaml` file for specific
//! checks." (kiro.dev/changelog/cli/introducing-kiro-reviewer-preview-cli).
//! The feature has no docs page yet. The file format is described in the README
//! of the reviewer's GitHub Action, kirodotdev/kiro-reviewer-action, read at
//! commit 38343df463d6795ee92c5dd62e5be6299b925e33 ("Give Kiro
//! repository-specific guidance"):
//!
//! - "Each rule needs an `id` (letters, digits, `-` and `_`, at most 64
//!   characters, unique) and a `rule` (at most 4,000 characters)."
//! - "a file can have up to 20 rules, each with up to 20 patterns."
//! - "An unknown field or invalid YAML fails the review with
//!   `UNSUPPORTED_RULE_FIELD` or `INVALID_RULES`."
//! - "# Findings below this confidence (1-10) are dropped. Default: 8."
//! - "it is read from the common ancestor, redacted before it is sent, and
//!   limited to 128 KB" (`rulesAutosdeYamlBytes: 131_072` in `src/limits.ts`).
//!
//! Only what those sentences state is checked. Field types, the other
//! sections of the file and the number of rules are left alone.
//!
//! The file is read from the repository root only ("add a
//! `REVIEW_RULES.yaml` file at the repository root"; the action runs
//! `git show <merge-base>:REVIEW_RULES.yaml` at the top level,
//! `src/collect/git.ts`). KR-RV-002 to KR-RV-006 check the root file;
//! KR-RV-007 reports a copy below the root, which is not read. In a monorepo a
//! rule is limited to one project with `file-patterns` ("A rule with
//! `file-patterns` applies only when the PR touches a matching file").

use crate::{
    config::PerFileLintConfig,
    diagnostics::Diagnostic,
    rules::{
        Validator, ValidatorMetadata,
        config_span::{Seg, YamlSpans},
        review_md::{KiroReviewerPlacement, kiro_reviewer_placement},
    },
};
use rust_i18n::t;
use serde_yaml::Value;
use std::{collections::HashMap, path::Path};

const RULE_IDS: &[&str] = &[
    "KR-RV-002",
    "KR-RV-003",
    "KR-RV-004",
    "KR-RV-005",
    "KR-RV-006",
    "KR-RV-007",
];

/// "at most 64 characters"
const ID_MAX_CHARS: usize = 64;
/// "a `rule` (at most 4,000 characters)"; the action counts Unicode code
/// points ("matches the service", `src/limits.ts`).
const RULE_MAX_CHARS: usize = 4_000;
/// "each with up to 20 patterns"
const PATTERNS_MAX: usize = 20;
/// "limited to 128 KB"
const FILE_MAX_BYTES: usize = 131_072;
/// The fields the README names for a custom rule.
const RULE_FIELDS: &[&str] = &["id", "rule", "blocking", "file-patterns"];

pub struct KiroReviewRulesValidator;

impl Validator for KiroReviewRulesValidator {
    fn metadata(&self) -> ValidatorMetadata {
        ValidatorMetadata {
            name: self.name(),
            rule_ids: RULE_IDS,
        }
    }

    fn validate_per_file(
        &self,
        path: &Path,
        content: &str,
        config: &PerFileLintConfig<'_>,
    ) -> Vec<Diagnostic> {
        match kiro_reviewer_placement(path, config) {
            Some(KiroReviewerPlacement::Root) => {}
            // KR-RV-007: Kiro reviewer reads the file from the repository
            // root only, so the rules of this copy are not applied.
            Some(KiroReviewerPlacement::BelowRoot(folder)) => {
                if !config.is_rule_enabled("KR-RV-007") {
                    return Vec::new();
                }
                let folder = folder.to_string_lossy().replace('\\', "/");
                return vec![
                    Diagnostic::info(
                        path.to_path_buf(),
                        1,
                        1,
                        "KR-RV-007",
                        t!("rules.kr_rv_007.message", folder = folder),
                    )
                    .with_suggestion(t!("rules.kr_rv_007.suggestion")),
                ];
            }
            None => return Vec::new(),
        }
        let mut checker = Checker {
            path,
            content,
            config,
            spans: None,
            diagnostics: Vec::new(),
        };
        checker.run();
        checker.diagnostics
    }
}

/// Most nodes a document may have, with every alias counted as a copy of its
/// anchor, for the document to be built and checked. A file within the 128 KB
/// limit that uses no aliases stays below it (a node takes at least two
/// bytes); aliases can multiply a small file past any memory budget
/// (`a: &a [x, x, ...]`, `b: &b [*a, *a, ...]`, `c: [*b, *b, ...]`).
const MAX_EXPANDED_NODES: usize = 100_000;

/// What one pass over the YAML events finds, without building the document.
struct Scan {
    /// The parser that locates keys rejects the document.
    syntax_error: bool,
    /// Nodes of the document once every alias is replaced by a copy of its
    /// anchor, which is what deserializing it builds. Saturates.
    expanded_nodes: usize,
}

fn scan(content: &str) -> Scan {
    use granit_parser::Event;
    // Nodes under each anchor, and (anchor, nodes so far) of each collection
    // that is still open.
    let mut anchored: HashMap<usize, usize> = HashMap::new();
    let mut open: Vec<(usize, usize)> = Vec::new();
    let mut total = 0usize;
    fn add(open: &mut [(usize, usize)], total: &mut usize, nodes: usize) {
        match open.last_mut() {
            Some((_, count)) => *count = count.saturating_add(nodes),
            None => *total = total.saturating_add(nodes),
        }
    }
    for event in granit_parser::Parser::new_from_str(content) {
        let Ok((event, _)) = event else {
            return Scan {
                syntax_error: true,
                expanded_nodes: total,
            };
        };
        match event {
            Event::Scalar { anchor_id, .. } => {
                if anchor_id != 0 {
                    anchored.insert(anchor_id, 1);
                }
                add(&mut open, &mut total, 1);
            }
            // An alias inside its own anchor has no size yet; the
            // deserializer rejects that document.
            Event::Alias { anchor_id, .. } => {
                let nodes = anchored.get(&anchor_id).copied().unwrap_or(1);
                add(&mut open, &mut total, nodes);
            }
            Event::SequenceStart { anchor_id, .. } | Event::MappingStart { anchor_id, .. } => {
                open.push((anchor_id, 1));
            }
            Event::SequenceEnd { .. } | Event::MappingEnd { .. } => {
                if let Some((anchor, nodes)) = open.pop() {
                    if anchor != 0 {
                        anchored.insert(anchor, nodes);
                    }
                    add(&mut open, &mut total, nodes);
                }
            }
            _ => {}
        }
    }
    Scan {
        syntax_error: false,
        expanded_nodes: total,
    }
}

struct Checker<'a> {
    path: &'a Path,
    content: &'a str,
    config: &'a PerFileLintConfig<'a>,
    spans: Option<Option<YamlSpans<'a>>>,
    diagnostics: Vec<Diagnostic>,
}

impl<'a> Checker<'a> {
    fn pos(&mut self, path: &[Seg<'_>]) -> (usize, usize) {
        let content = self.content;
        self.spans
            .get_or_insert_with(|| YamlSpans::parse(content))
            .as_ref()
            .map_or((1, 1), |spans| spans.pos(path))
    }

    fn warn(&mut self, rule: &str, at: (usize, usize), message: String, suggestion: String) {
        if self.config.is_rule_enabled(rule) {
            self.diagnostics.push(
                Diagnostic::warning(self.path.to_path_buf(), at.0, at.1, rule, message)
                    .with_suggestion(suggestion),
            );
        }
    }

    fn run(&mut self) {
        // KR-RV-004: the whole file is "limited to 128 KB".
        if self.content.len() > FILE_MAX_BYTES {
            self.warn(
                "KR-RV-004",
                (1, 1),
                t!("rules.kr_rv_004.file_size", size = self.content.len()).to_string(),
                t!("rules.kr_rv_004.suggestion").to_string(),
            );
        }

        // Guards before the document is built: the nesting limit the other
        // YAML validators apply, and a bound on what aliases expand to. A
        // file past either is not checked further.
        if crate::parsers::frontmatter::check_yaml_depth(self.content).is_err() {
            return;
        }
        let scan = scan(self.content);
        if scan.syntax_error {
            // KR-RV-002, when the second parser rejects the document too.
            // That parse builds nothing, so aliases cost no memory.
            if let Err(error) = serde_yaml::from_str::<serde::de::IgnoredAny>(self.content) {
                let at = error
                    .location()
                    .map_or((1, 1), |location| (location.line(), location.column()));
                self.warn(
                    "KR-RV-002",
                    at,
                    t!("rules.kr_rv_002.message", error = error.to_string()).to_string(),
                    t!("rules.kr_rv_002.suggestion").to_string(),
                );
            }
            return;
        }
        if scan.expanded_nodes > MAX_EXPANDED_NODES {
            return;
        }
        // A document only one parser rejects (duplicate keys, several
        // documents) may still load in Kiro: it is neither reported nor
        // checked further.
        let Ok(document) = serde_yaml::from_str::<Value>(self.content) else {
            return;
        };

        // A YAML merge key (`<<: *defaults`) contributes its fields to the
        // rule; a document whose merge keys do not resolve is checked as
        // written. The copy is bounded by MAX_EXPANDED_NODES.
        let mut merged = document.clone();
        let document = if merged.apply_merge().is_ok() {
            merged
        } else {
            document
        };

        self.check_threshold(&document);
        if let Some(rules) = document.get("custom-rules").and_then(Value::as_sequence) {
            self.check_rules(rules);
        }
    }

    /// KR-RV-006: "Findings below this confidence (1-10) are dropped."
    fn check_threshold(&mut self, document: &Value) {
        let Some(threshold) = document
            .get("default-rule")
            .and_then(|section| section.get("confidence-threshold"))
            .and_then(Value::as_f64)
        else {
            return;
        };
        if (1.0..=10.0).contains(&threshold) {
            return;
        }
        let at = self.pos(&[Seg::Key("default-rule"), Seg::Key("confidence-threshold")]);
        self.warn(
            "KR-RV-006",
            at,
            t!("rules.kr_rv_006.message", value = threshold).to_string(),
            t!("rules.kr_rv_006.suggestion").to_string(),
        );
    }

    fn check_rules(&mut self, rules: &[Value]) {
        // Index of the first rule with each id.
        let mut seen: HashMap<&str, usize> = HashMap::new();
        for (index, rule) in rules.iter().enumerate() {
            let entry = [Seg::Key("custom-rules"), Seg::Index(index)];
            let number = index + 1;
            let fields = rule.as_mapping();
            let field = |name: &str| fields.and_then(|fields| fields.get(name));
            // A YAML scalar that is not a string (`id: 7`) is left alone:
            // the README does not say how Kiro reads it.
            let missing = |value: Option<&Value>| match value {
                None | Some(Value::Null) => true,
                Some(Value::String(text)) => text.trim().is_empty(),
                Some(_) => false,
            };
            let id = field("id").and_then(Value::as_str).unwrap_or_default();
            let label = if id.is_empty() {
                format!("#{number}")
            } else {
                id.to_string()
            };

            // KR-RV-003: "Each rule needs an id (letters, digits, - and _, at
            // most 64 characters, unique) and a rule".
            if missing(field("id")) {
                let at = self.pos(&[entry[0], entry[1], Seg::Key("id")]);
                self.warn(
                    "KR-RV-003",
                    at,
                    t!("rules.kr_rv_003.missing_id", number = number).to_string(),
                    t!("rules.kr_rv_003.suggestion").to_string(),
                );
            } else if !id.is_empty() {
                let at = self.pos(&[entry[0], entry[1], Seg::Key("id")]);
                let length = id.chars().count();
                if !id
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'))
                {
                    self.warn(
                        "KR-RV-003",
                        at,
                        t!("rules.kr_rv_003.id_characters", id = id).to_string(),
                        t!("rules.kr_rv_003.suggestion").to_string(),
                    );
                } else if length > ID_MAX_CHARS {
                    self.warn(
                        "KR-RV-003",
                        at,
                        t!("rules.kr_rv_003.id_length", id = id, length = length).to_string(),
                        t!("rules.kr_rv_003.suggestion").to_string(),
                    );
                }
                match seen.get(id) {
                    Some(first) => self.warn(
                        "KR-RV-003",
                        at,
                        t!("rules.kr_rv_003.duplicate_id", id = id, first = first + 1).to_string(),
                        t!("rules.kr_rv_003.suggestion").to_string(),
                    ),
                    None => {
                        seen.insert(id, index);
                    }
                }
            }
            if missing(field("rule")) {
                let at = self.pos(&[entry[0], entry[1], Seg::Key("rule")]);
                self.warn(
                    "KR-RV-003",
                    at,
                    t!("rules.kr_rv_003.missing_rule", rule = label.as_str()).to_string(),
                    t!("rules.kr_rv_003.suggestion").to_string(),
                );
            }

            // KR-RV-004: "a rule (at most 4,000 characters)" and "each with
            // up to 20 patterns".
            if let Some(length) = field("rule")
                .and_then(Value::as_str)
                .map(|text| text.chars().count())
                .filter(|length| *length > RULE_MAX_CHARS)
            {
                let at = self.pos(&[entry[0], entry[1], Seg::Key("rule")]);
                self.warn(
                    "KR-RV-004",
                    at,
                    t!(
                        "rules.kr_rv_004.rule_length",
                        rule = label.as_str(),
                        length = length
                    )
                    .to_string(),
                    t!("rules.kr_rv_004.suggestion").to_string(),
                );
            }
            if let Some(count) = field("file-patterns")
                .and_then(Value::as_sequence)
                .map(Vec::len)
                .filter(|count| *count > PATTERNS_MAX)
            {
                let at = self.pos(&[entry[0], entry[1], Seg::Key("file-patterns")]);
                self.warn(
                    "KR-RV-004",
                    at,
                    t!(
                        "rules.kr_rv_004.patterns",
                        rule = label.as_str(),
                        count = count
                    )
                    .to_string(),
                    t!("rules.kr_rv_004.suggestion").to_string(),
                );
            }

            // KR-RV-005: "An unknown field ... fails the review with
            // UNSUPPORTED_RULE_FIELD".
            let unknown: Vec<&str> = fields
                .into_iter()
                .flat_map(|fields| fields.keys())
                .filter_map(Value::as_str)
                .filter(|name| !RULE_FIELDS.contains(name))
                .collect();
            for name in unknown {
                if !self.config.is_rule_enabled("KR-RV-005") {
                    break;
                }
                let at = self.pos(&[entry[0], entry[1], Seg::Key(name)]);
                self.diagnostics.push(
                    Diagnostic::info(
                        self.path.to_path_buf(),
                        at.0,
                        at.1,
                        "KR-RV-005",
                        t!(
                            "rules.kr_rv_005.message",
                            field = name,
                            rule = label.as_str()
                        ),
                    )
                    .with_suggestion(t!("rules.kr_rv_005.suggestion")),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::LintConfig, diagnostics::DiagnosticLevel, fs::MockFileSystem};
    use std::sync::Arc;

    /// A project that uses Kiro, rooted at /project.
    fn kiro_project() -> LintConfig {
        let fs = Arc::new(MockFileSystem::new());
        fs.add_dir("/project/.kiro");
        fs.add_dir("/project/.git");
        let mut config = LintConfig::default();
        config.set_fs(fs);
        config.set_root_dir("/project".into());
        config
    }

    fn validate_in(path: &str, content: &str, config: &LintConfig) -> Vec<Diagnostic> {
        let path = Path::new(path);
        KiroReviewRulesValidator.validate_per_file(path, content, &config.for_path(path))
    }

    fn validate(content: &str) -> Vec<Diagnostic> {
        validate_in("/project/REVIEW_RULES.yaml", content, &kiro_project())
    }

    fn rules_in(path: &str, content: &str, config: &LintConfig) -> Vec<String> {
        validate_in(path, content, config)
            .into_iter()
            .map(|diagnostic| diagnostic.rule)
            .collect()
    }

    /// A repository rooted at `root` with these directories, each added with
    /// the directories above it, as the mock file system lists only what it
    /// was given.
    fn repository(root: &str, directories: &[&str]) -> (Arc<MockFileSystem>, LintConfig) {
        let fs = Arc::new(MockFileSystem::new());
        fs.add_dir(root);
        fs.add_dir(format!("{root}/.git"));
        for directory in directories {
            let mut path = root.to_string();
            for part in directory.split('/') {
                path = format!("{path}/{part}");
                fs.add_dir(&path);
            }
        }
        let mut config = LintConfig::default();
        config.set_fs(fs.clone());
        config.set_root_dir(root.into());
        (fs, config)
    }

    fn found(content: &str) -> Vec<(&'static str, usize)> {
        validate(content)
            .iter()
            .map(|diagnostic| {
                let rule = RULE_IDS
                    .iter()
                    .find(|id| **id == diagnostic.rule)
                    .expect("a KR-RV rule");
                (*rule, diagnostic.line)
            })
            .collect()
    }

    /// The example of the reviewer action's README, verbatim.
    const README_EXAMPLE: &str = "# Findings below this confidence (1-10) are dropped. Default: 8.
default-rule:
  confidence-threshold: 7

custom-rules:
  # Blocking: any finding against this rule fails the check.
  - id: no-sql-concat
    rule: Build SQL with parameters, never by string concatenation or template literals.
    blocking: true
    file-patterns: ['src/**/*.ts']

  - id: handler-input-validation
    rule: >-
      Every API handler validates its request body with the zod schema in
      src/schemas before using it. Flag handlers that read req.body directly.
    blocking: true
    file-patterns: ['src/handlers/**/*.ts']

  # Non-blocking: reported, and fails the check only if its severity is blocking.
  - id: no-console-log
    rule: Use the logger in src/log.ts instead of console.log. Test files are exempt.
    file-patterns: ['src/**/*.ts']

  # No file-patterns: applies to every PR.
  - id: changelog-entry
    rule: User-visible behavior changes need an entry in CHANGELOG.md.

file-exclusions:
  use-defaults: true # keep the built-in generated, fixture, lock and vendored skips
  exclude: ['docs/gen/**', 'src/**/*.pb.ts']
  include: ['test/fixtures/contracts/**'] # review these even though fixtures are skipped by default
";

    #[test]
    fn documented_example_is_clean() {
        assert!(validate(README_EXAMPLE).is_empty());
        // Sections and shapes the README does not describe are left alone.
        for content in [
            "",
            "# only a comment\n",
            "custom-rules: []\n",
            "custom-rules: none\n",
            "default-rule:\n  confidence-threshold: high\n",
            "future-section:\n  anything: true\n",
            "- a\n- b\n",
        ] {
            assert!(validate(content).is_empty(), "{content}");
        }
    }

    #[test]
    fn kr_rv_002_invalid_yaml() {
        let diagnostics = validate("custom-rules:\n  - id: a\n    rule: [unclosed\n");
        assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
        assert_eq!(diagnostics[0].rule, "KR-RV-002");
        assert_eq!(diagnostics[0].level, DiagnosticLevel::Warning);
        assert!(diagnostics[0].message.contains("INVALID_RULES"));
        // Nothing else is reported for a file that does not parse.
        assert_eq!(
            found("custom-rules:\n  - id: 'a\n    rule: x\n")
                .iter()
                .map(|(rule, _)| *rule)
                .collect::<Vec<_>>(),
            ["KR-RV-002"]
        );
        // Parsers disagree about repeated keys and several documents, so
        // these are neither reported nor checked further.
        for content in [
            "custom-rules: []\ncustom-rules: []\n",
            "custom-rules: []\n---\ncustom-rules:\n  - id: a b\n",
        ] {
            assert!(validate(content).is_empty(), "{content}");
        }
    }

    #[test]
    fn kr_rv_003_id_and_rule_are_required() {
        assert_eq!(
            found(
                "custom-rules:\n  - rule: Use the logger.\n  - id: no-console-log\n  - id: ''\n    rule: ''\n  - just text\n"
            ),
            [
                ("KR-RV-003", 2),
                ("KR-RV-003", 3),
                ("KR-RV-003", 4),
                ("KR-RV-003", 5),
                ("KR-RV-003", 6),
                ("KR-RV-003", 6),
            ]
        );
        let diagnostics = validate("custom-rules:\n  - id: no-console-log\n    rule:\n");
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].level, DiagnosticLevel::Warning);
        assert!(diagnostics[0].message.contains("no-console-log"));
        // An id that YAML reads as a number or a boolean is not judged.
        assert!(
            validate("custom-rules:\n  - id: 7\n    rule: x\n  - id: true\n    rule: y\n")
                .is_empty()
        );
    }

    #[test]
    fn kr_rv_003_id_format_and_uniqueness() {
        let long = "a".repeat(65);
        let content = format!(
            "custom-rules:\n  - id: no sql\n    rule: x\n  - id: caf\u{e9}\n    rule: x\n  - id: {long}\n    rule: x\n  - id: dup\n    rule: x\n  - id: dup\n    rule: y\n"
        );
        assert_eq!(
            found(&content),
            [
                ("KR-RV-003", 2),
                ("KR-RV-003", 4),
                ("KR-RV-003", 6),
                ("KR-RV-003", 10),
            ]
        );
        let messages: Vec<String> = validate(&content)
            .into_iter()
            .map(|diagnostic| diagnostic.message)
            .collect();
        assert!(messages[2].contains("65"), "{messages:?}");
        assert!(
            messages[3].contains("dup") && messages[3].contains('4'),
            "{messages:?}"
        );
        // The documented alphabet and the longest id are accepted; ids that
        // differ in case are different ids.
        let longest = "a".repeat(64);
        assert!(
            validate(&format!(
                "custom-rules:\n  - id: {longest}\n    rule: x\n  - id: A-b_9\n    rule: x\n  - id: a-b_9\n    rule: x\n"
            ))
            .is_empty()
        );
    }

    /// A document whose aliases expand to a million nodes: 100 scalars,
    /// repeated 100 times, repeated 100 times, with a broken custom rule.
    fn alias_bomb() -> String {
        let list = |item: &str| vec![item; 100].join(", ");
        format!(
            "a: &a [{}]\nb: &b [{}]\nc: [{}]\ncustom-rules:\n  - id: a b\n",
            list("x"),
            list("*a"),
            list("*b")
        )
    }

    #[test]
    fn alias_expansion_is_bounded_before_the_document_is_built() {
        let bomb = alias_bomb();
        assert!(bomb.len() < 2_000);
        let scanned = scan(&bomb);
        assert!(!scanned.syntax_error);
        assert!(
            scanned.expanded_nodes > 1_000_000,
            "{}",
            scanned.expanded_nodes
        );
        // Not built, so not checked: the broken id goes unreported.
        assert!(validate(&bomb).is_empty());
        // Deeper chains saturate instead of overflowing.
        let mut deep = String::from("l0: &l0 [x, x, x, x, x, x, x, x, x, x]\n");
        for level in 1..40 {
            let previous = level - 1;
            let items = vec![format!("*l{previous}"); 10].join(", ");
            deep.push_str(&format!("l{level}: &l{level} [{items}]\n"));
        }
        assert!(scan(&deep).expanded_nodes > MAX_EXPANDED_NODES);
        assert!(validate(&deep).is_empty());
        // A broken document is still reported without being built.
        let broken = format!("{bomb}extra: [unclosed\n");
        let diagnostics = validate(&broken);
        assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
        assert_eq!(diagnostics[0].rule, "KR-RV-002");

        // Ordinary alias use stays within the bound and is checked.
        let modest = "patterns: &ts ['src/**/*.ts']\ncustom-rules:\n  - id: a b\n    rule: x\n    file-patterns: *ts\n  - id: ok\n    rule: y\n    file-patterns: *ts\n";
        assert!(scan(modest).expanded_nodes < 100);
        assert_eq!(found(modest), [("KR-RV-003", 3)]);
    }

    #[test]
    fn nesting_past_the_yaml_depth_limit_is_not_checked() {
        let nested = format!(
            "custom-rules:\n  - id: a b\nextra: {}x{}\n",
            "[".repeat(40),
            "]".repeat(40)
        );
        assert!(validate(&nested).is_empty());
        // The same file without the deep value is checked.
        assert_eq!(found("custom-rules:\n  - id: a b\nextra: [[x]]\n").len(), 2);
    }

    #[test]
    fn merge_keys_supply_rule_fields() {
        let content = "defaults: &defaults\n  rule: Build SQL with parameters.\n  blocking: true\ncustom-rules:\n  - id: no-sql-concat\n    <<: *defaults\n";
        assert!(validate(content).is_empty(), "{:?}", validate(content));
    }

    #[test]
    fn kr_rv_004_limits() {
        // 4,000 characters is the limit, counted in code points.
        let at_limit = "\u{e9}".repeat(4_000);
        assert!(validate(&format!("custom-rules:\n  - id: a\n    rule: {at_limit}\n")).is_empty());
        let over = "x".repeat(4_001);
        let diagnostics = validate(&format!("custom-rules:\n  - id: a\n    rule: {over}\n"));
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].rule, "KR-RV-004");
        assert_eq!(diagnostics[0].line, 3);
        assert!(
            diagnostics[0].message.contains("4001"),
            "{}",
            diagnostics[0].message
        );

        let patterns = |count: usize| {
            let list: Vec<String> = (0..count).map(|n| format!("'src/{n}/**'")).collect();
            format!(
                "custom-rules:\n  - id: a\n    rule: x\n    file-patterns: [{}]\n",
                list.join(", ")
            )
        };
        assert!(validate(&patterns(20)).is_empty());
        assert_eq!(found(&patterns(21)), [("KR-RV-004", 4)]);

        // 131,072 bytes is the limit for the whole file.
        let padding = |bytes: usize| format!("custom-rules: []\n#{}\n", "x".repeat(bytes - 19));
        assert_eq!(padding(FILE_MAX_BYTES).len(), FILE_MAX_BYTES);
        assert!(validate(&padding(FILE_MAX_BYTES)).is_empty());
        let diagnostics = validate(&padding(FILE_MAX_BYTES + 1));
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].rule, "KR-RV-004");
        assert!(
            diagnostics[0].message.contains("131073"),
            "{}",
            diagnostics[0].message
        );
    }

    #[test]
    fn kr_rv_005_unknown_rule_field() {
        let diagnostics = validate(
            "custom-rules:\n  - id: a\n    rule: x\n    blocking: false\n    file_patterns: ['src/**']\n    severity: high\n",
        );
        assert_eq!(diagnostics.len(), 2, "{diagnostics:?}");
        for (diagnostic, (field, line)) in diagnostics
            .iter()
            .zip([("file_patterns", 5), ("severity", 6)])
        {
            assert_eq!(diagnostic.rule, "KR-RV-005");
            assert_eq!(diagnostic.level, DiagnosticLevel::Info);
            assert_eq!(diagnostic.line, line);
            assert!(diagnostic.message.contains(field), "{}", diagnostic.message);
            assert!(diagnostic.message.contains("UNSUPPORTED_RULE_FIELD"));
        }
        // Fields outside custom-rules entries are not judged.
        assert!(
            validate("default-rule:\n  confidence-threshold: 8\n  mode: strict\nextra: 1\n")
                .is_empty()
        );
    }

    #[test]
    fn kr_rv_006_confidence_threshold() {
        for value in ["1", "10", "7.5", "8"] {
            let content = format!("default-rule:\n  confidence-threshold: {value}\n");
            assert!(validate(&content).is_empty(), "{value}");
        }
        for value in ["0", "11", "0.8", "-3", "80"] {
            let content = format!("default-rule:\n  confidence-threshold: {value}\n");
            let diagnostics = validate(&content);
            assert_eq!(diagnostics.len(), 1, "{value}");
            assert_eq!(diagnostics[0].rule, "KR-RV-006");
            assert_eq!(diagnostics[0].level, DiagnosticLevel::Warning);
            assert_eq!((diagnostics[0].line, diagnostics[0].column), (2, 3));
            assert!(
                diagnostics[0].message.contains(value),
                "{}",
                diagnostics[0].message
            );
        }
    }

    const BROKEN: &str = "default-rule:\n  confidence-threshold: 0\ncustom-rules:\n  - id: a b\n";

    #[test]
    fn only_the_repository_root_of_a_kiro_project_is_checked() {
        let config = kiro_project();
        assert!(!validate_in("/project/REVIEW_RULES.yaml", BROKEN, &config).is_empty());
        // Kiro reads the file at the repository root only: a copy below it
        // gets KR-RV-007 and none of the content rules.
        assert_eq!(
            rules_in("/project/docs/REVIEW_RULES.yaml", BROKEN, &config),
            ["KR-RV-007"]
        );

        // No .kiro directory and no tool selection: not a Kiro project.
        let fs = Arc::new(MockFileSystem::new());
        fs.add_dir("/plain/.git");
        let mut plain = LintConfig::default();
        plain.set_fs(fs.clone());
        plain.set_root_dir("/plain".into());
        assert!(validate_in("/plain/REVIEW_RULES.yaml", BROKEN, &plain).is_empty());
        // Selecting Kiro is enough, and selecting another tool rules it out.
        plain.set_tools(vec!["kiro".to_string()]);
        assert!(!validate_in("/plain/REVIEW_RULES.yaml", BROKEN, &plain).is_empty());
        let mut other = kiro_project();
        other.set_tools(vec!["claude-code".to_string()]);
        assert!(validate_in("/project/REVIEW_RULES.yaml", BROKEN, &other).is_empty());

        // Without a configured root, the nearest .git entry marks it. With
        // neither, the root is unknown and nothing is checked.
        let fs = Arc::new(MockFileSystem::new());
        fs.add_dir("/work/app/.kiro");
        let mut bare = LintConfig::default();
        bare.set_fs(fs.clone());
        assert!(validate_in("/work/app/REVIEW_RULES.yaml", BROKEN, &bare).is_empty());
        fs.add_dir("/work/app/.git");
        assert!(!validate_in("/work/app/REVIEW_RULES.yaml", BROKEN, &bare).is_empty());
        assert_eq!(
            rules_in("/work/app/src/REVIEW_RULES.yaml", BROKEN, &bare),
            ["KR-RV-007"]
        );

        // A workflow that runs the reviewer action shows Kiro use, as it does
        // for REVIEW.md (KR-RV-001); another workflow does not.
        let fs = Arc::new(MockFileSystem::new());
        fs.add_dir("/ci/.git");
        fs.add_dir("/ci/.github");
        fs.add_dir("/ci/.github/workflows");
        fs.add_file("/ci/.github/workflows/ci.yml", "jobs: {}\n");
        let mut action = LintConfig::default();
        action.set_fs(fs.clone());
        action.set_root_dir("/ci".into());
        assert!(validate_in("/ci/REVIEW_RULES.yaml", BROKEN, &action).is_empty());
        fs.add_file(
            "/ci/.github/workflows/kiro-review.yml",
            "steps:\n  - uses: kirodotdev/kiro-reviewer-action@v0.0.2\n",
        );
        assert!(!validate_in("/ci/REVIEW_RULES.yaml", BROKEN, &action).is_empty());
    }

    #[test]
    fn a_kiro_project_below_the_root_shows_kiro_use_for_the_root_file() {
        // A monorepo where Kiro works in packages/api: the reviewer still
        // reads REVIEW_RULES.yaml from the repository root.
        let (_, mono) = repository("/mono", &["packages/api/.kiro", "packages/web/src"]);
        assert_eq!(
            rules_in("/mono/REVIEW_RULES.yaml", BROKEN, &mono),
            ["KR-RV-006", "KR-RV-003", "KR-RV-003"]
        );
        assert!(validate_in("/mono/REVIEW_RULES.yaml", README_EXAMPLE, &mono).is_empty());
        // The fourth level below the root is searched, the fifth is not.
        let (_, fourth) = repository("/deep", &["services/payments/api/.kiro"]);
        assert!(!validate_in("/deep/REVIEW_RULES.yaml", BROKEN, &fourth).is_empty());
        let (_, fifth) = repository("/deeper", &["org/services/payments/api/.kiro"]);
        assert!(validate_in("/deeper/REVIEW_RULES.yaml", BROKEN, &fifth).is_empty());
        // A fixture's or a vendored project's .kiro is not this repository's,
        // and hidden directories are not entered.
        for directory in [
            "tests/fixtures/app/.kiro",
            "examples/demo/.kiro",
            "vendor/tool/.kiro",
            "node_modules/pkg/.kiro",
            ".cache/app/.kiro",
            // Scaffolding and build output, by name or by a part of it.
            "templates/service/.kiro",
            "test-fixtures/app/.kiro",
            "dist/app/.kiro",
        ] {
            let (_, config) = repository("/other", &[directory]);
            assert!(
                validate_in("/other/REVIEW_RULES.yaml", BROKEN, &config).is_empty(),
                "{directory}"
            );
        }
        // A submodule or a nested clone is another repository: its .kiro
        // does not show Kiro use here.
        let (_, nested) = repository("/outer", &["libs/tool/.git", "libs/tool/.kiro"]);
        assert!(validate_in("/outer/REVIEW_RULES.yaml", BROKEN, &nested).is_empty());
        // A symbolic link to a project is not followed.
        let (fs, linked) = repository("/linked", &["packages"]);
        fs.add_dir("/elsewhere/app");
        fs.add_dir("/elsewhere/app/.kiro");
        fs.add_symlink("/linked/packages/app", "/elsewhere/app");
        assert!(validate_in("/linked/REVIEW_RULES.yaml", BROKEN, &linked).is_empty());
        // Another selected tool rules Kiro out, as it does for a root .kiro.
        let (_, mut other) = repository("/mono", &["packages/api/.kiro"]);
        other.set_tools(vec!["claude-code".to_string()]);
        assert!(validate_in("/mono/REVIEW_RULES.yaml", BROKEN, &other).is_empty());
    }

    #[test]
    fn kr_rv_007_copy_below_the_repository_root() {
        let (fs, mono) = repository("/mono", &["packages/api/.kiro", "packages/web"]);
        // In the Kiro project and in a sibling project alike: neither is read.
        for folder in ["packages/api", "packages/web", "docs"] {
            let path = format!("/mono/{folder}/REVIEW_RULES.yaml");
            let diagnostics = validate_in(&path, BROKEN, &mono);
            assert_eq!(diagnostics.len(), 1, "{folder}: {diagnostics:?}");
            assert_eq!(diagnostics[0].rule, "KR-RV-007");
            assert_eq!(diagnostics[0].level, DiagnosticLevel::Info);
            assert_eq!((diagnostics[0].line, diagnostics[0].column), (1, 1));
            assert!(
                diagnostics[0].message.contains(folder),
                "{}",
                diagnostics[0].message
            );
        }
        // The root file is the one Kiro reads: no KR-RV-007 there.
        assert!(!rules_in("/mono/REVIEW_RULES.yaml", BROKEN, &mono).contains(&"KR-RV-007".into()));
        // Test data, examples and other people's code are left alone.
        for folder in [
            "tests/fixtures/review",
            "packages/api/__fixtures__",
            "examples/basic",
            "vendor/tool",
            "third_party/lib",
            "templates/service",
            "packages/api/test-fixtures",
            "dist",
        ] {
            let path = format!("/mono/{folder}/REVIEW_RULES.yaml");
            assert!(validate_in(&path, BROKEN, &mono).is_empty(), "{folder}");
        }
        // A folder with its own .git entry is another repository, with its
        // own root: nothing is said about its files from here.
        fs.add_dir("/mono/libs/tool/.git");
        for path in [
            "/mono/libs/tool/REVIEW_RULES.yaml",
            "/mono/libs/tool/sub/REVIEW_RULES.yaml",
        ] {
            assert!(validate_in(path, BROKEN, &mono).is_empty(), "{path}");
        }
        // No Kiro in the repository, another selected tool, a Kiro CLI
        // without the reviewer, or the rule turned off: no finding.
        let (_, plain) = repository("/plain", &["packages/api"]);
        assert!(validate_in("/plain/packages/api/REVIEW_RULES.yaml", BROKEN, &plain).is_empty());
        let (_, mut config) = repository("/mono", &["packages/api/.kiro"]);
        config.set_tools(vec!["claude-code".to_string()]);
        assert!(validate_in("/mono/packages/api/REVIEW_RULES.yaml", BROKEN, &config).is_empty());
        let (_, mut config) = repository("/mono", &["packages/api/.kiro"]);
        config.tool_versions_mut().kiro = Some("3.8.0".to_string());
        assert!(validate_in("/mono/packages/api/REVIEW_RULES.yaml", BROKEN, &config).is_empty());
        let (_, mut config) = repository("/mono", &["packages/api/.kiro"]);
        config.rules_mut().disabled_rules = vec!["KR-RV-007".to_string()];
        assert!(validate_in("/mono/packages/api/REVIEW_RULES.yaml", BROKEN, &config).is_empty());
    }

    #[test]
    fn a_kiro_cli_pinned_before_the_reviewer_is_not_checked() {
        let mut config = kiro_project();
        config.tool_versions_mut().kiro = Some("3.8.0".to_string());
        assert!(validate_in("/project/REVIEW_RULES.yaml", BROKEN, &config).is_empty());
        config.tool_versions_mut().kiro = Some("3.8.1".to_string());
        assert!(!validate_in("/project/REVIEW_RULES.yaml", BROKEN, &config).is_empty());
    }

    #[test]
    fn rules_can_be_disabled() {
        let mut config = kiro_project();
        config.rules_mut().disabled_rules = RULE_IDS.iter().map(|id| id.to_string()).collect();
        let content =
            "default-rule:\n  confidence-threshold: 0\ncustom-rules:\n  - id: a b\n    extra: 1\n";
        assert!(validate_in("/project/REVIEW_RULES.yaml", content, &config).is_empty());
    }
}
