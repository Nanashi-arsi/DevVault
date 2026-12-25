//! Heuristics for importing untyped documents: kind detection, auto-tags, and content fingerprints.

use std::collections::BTreeSet;

use crate::domain::CardKind;

const SHELL_LANGS: &[&str] = &[
    "bash", "sh", "shell", "zsh", "fish", "console", "powershell", "pwsh", "ps1", "cmd", "bat",
];
/// Fence languages that mean "plain text output", not source code.
const TEXT_LANGS: &[&str] = &["", "text", "txt", "log", "plain", "plaintext", "output"];
const ERROR_SIGNALS: &[&str] = &[
    "traceback",
    "stack trace",
    "stacktrace",
    "exception",
    "panicked at",
    "error:",
    "fatal:",
];

/// Fence language aliases mapped to tag names.
const LANGUAGE_TAGS: &[(&str, &str)] = &[
    ("rs", "rust"),
    ("js", "javascript"),
    ("ts", "typescript"),
    ("py", "python"),
    ("kt", "kotlin"),
    ("cs", "csharp"),
    ("sh", "bash"),
    ("ps1", "powershell"),
    ("yml", "yaml"),
];

/// Keyword tags. A tag is added when any listed word appears as a whole token.
const KEYWORD_TAGS: &[(&str, &[&str])] = &[
    ("error", &["error", "exception", "traceback", "panic", "fatal"]),
    ("http", &["http", "https", "fetch", "endpoint", "curl"]),
    ("git", &["git", "commit", "rebase", "branch"]),
    ("gradle", &["gradle", "gradlew"]),
    ("docker", &["docker", "dockerfile", "compose"]),
    ("sql", &["sql", "select", "sqlite"]),
    ("npm", &["npm", "npx", "pnpm", "yarn"]),
    ("cargo", &["cargo", "rustc", "crate"]),
    ("tauri", &["tauri"]),
];

const MAX_AUTO_TAGS: usize = 6;

/// Language of a fence info string, e.g. "rust" for "rust title=main.rs".
pub fn fence_language(info: &str) -> String {
    info.split_whitespace()
        .next()
        .unwrap_or("")
        .trim_start_matches('.')
        .to_lowercase()
}

pub fn is_shell(lang: &str) -> bool {
    SHELL_LANGS.contains(&lang)
}

fn has_prompt_line(text: &str) -> bool {
    text.lines().any(|line| {
        let t = line.trim_start();
        t.starts_with("$ ") || t.starts_with("PS> ")
    })
}

fn has_checklist(text: &str) -> bool {
    text.lines().any(|line| {
        let t = line.trim_start();
        t.starts_with("- [ ]") || t.starts_with("- [x]") || t.starts_with("- [X]")
    })
}

fn has_url(text: &str) -> bool {
    text.contains("http://") || text.contains("https://")
}

fn has_error_signal(text: &str) -> bool {
    let lower = text.to_lowercase();
    ERROR_SIGNALS.iter().any(|signal| lower.contains(signal))
}

/// Detects the card kind of an untyped document.
///
/// `fence` is the info string of the first fenced block, if the document has one.
/// Order: shell fence or prompt line → command; error signal in a text block → error;
/// any other fence → code; checklist items → checklist; URL → doc; otherwise code.
pub fn detect_kind(body: &str, fence: Option<&str>) -> CardKind {
    let lang = fence.map(fence_language);
    if let Some(l) = &lang {
        if is_shell(l) {
            return CardKind::Command;
        }
    } else if has_prompt_line(body) {
        return CardKind::Command;
    }

    let text_block = match &lang {
        None => true,
        Some(l) => TEXT_LANGS.contains(&l.as_str()),
    };
    if text_block && has_error_signal(body) {
        return CardKind::Error;
    }
    if lang.is_some() {
        return CardKind::Code;
    }
    if has_checklist(body) {
        return CardKind::Checklist;
    }
    if has_url(body) {
        return CardKind::Doc;
    }
    CardKind::Code
}

/// Tags derived from the code language and simple keywords. Never touches user tags.
pub fn auto_tags(language: &str, text: &str) -> Vec<String> {
    let mut tags: BTreeSet<String> = BTreeSet::new();

    let lang = language.trim().to_lowercase();
    if !lang.is_empty() && !TEXT_LANGS.contains(&lang.as_str()) {
        let name = LANGUAGE_TAGS
            .iter()
            .find(|(alias, _)| *alias == lang)
            .map(|(_, tag)| tag.to_string())
            .unwrap_or(lang);
        tags.insert(name);
    }

    let lower = text.to_lowercase();
    let words: BTreeSet<&str> = lower
        .split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_' || c == '.'))
        .map(|w| w.trim_matches('.'))
        .filter(|w| !w.is_empty())
        .collect();
    for (tag, needles) in KEYWORD_TAGS {
        if needles.iter().any(|needle| words.contains(needle)) {
            tags.insert(tag.to_string());
        }
    }

    tags.into_iter().take(MAX_AUTO_TAGS).collect()
}

/// Stable 64-bit FNV-1a hash of `text`, as 16 hex digits. Used for duplicate detection.
pub fn fingerprint(text: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}
