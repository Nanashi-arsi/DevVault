use std::path::PathBuf;

use dev_vault_core::domain::{Card, CardFilter, CardKind, CodeCard, current_timestamp};
use dev_vault_core::heuristics::auto_tags;
use dev_vault_core::markdown::parse_document;
use dev_vault_core::repositories::CardRepository;
use dev_vault_core::sqlite::SqliteStore;
use dev_vault_core::transfer::{
    export_json, export_markdown_dir, import_folder, import_json,
};
use dev_vault_core::use_cases::create_card;

fn code_card(title: &str, code: &str, tags: &[&str]) -> Card {
    let now = current_timestamp();
    Card::Code(CodeCard {
        id: String::new(),
        title: title.to_string(),
        description: "Sample description".to_string(),
        language: "rust".to_string(),
        code: code.to_string(),
        tags: tags.iter().map(|t| t.to_string()).collect(),
        created_at: now,
        updated_at: now,
    })
}

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dv-{label}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn json_backup_round_trips_into_empty_vault() {
    let mut source = SqliteStore::open_in_memory().unwrap();
    create_card(&mut source, code_card("Parse flags", "fn main() {}", &["cli"])).unwrap();
    let json = export_json(&source).unwrap();

    let mut target = SqliteStore::open_in_memory().unwrap();
    let report = import_json(&mut target, &json).unwrap();
    assert_eq!(report.imported, 1);
    assert_eq!(report.updated, 0);

    let cards = target.list(&CardFilter::default()).unwrap();
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].title(), "Parse flags");
    assert_eq!(cards[0].tags(), ["cli".to_string()].as_slice());
}

#[test]
fn json_import_rejects_unknown_format_version() {
    let mut store = SqliteStore::open_in_memory().unwrap();
    let source = r#"{"formatVersion": 2, "exportedAt": "2026-12-25T00:00:00Z", "cards": [], "tags": []}"#;
    assert!(import_json(&mut store, source).is_err());
}

#[test]
fn json_import_is_all_or_nothing() {
    let mut store = SqliteStore::open_in_memory().unwrap();
    let source = r#"{"formatVersion": 1, "exportedAt": "2026-12-25T00:00:00Z", "tags": [],
        "cards": [
          {"kind": "code", "id": "a1", "title": "Good", "description": "", "language": "rust",
           "code": "x", "tags": [], "created_at": "2026-12-25T00:00:00Z", "updated_at": "2026-12-25T00:00:00Z"},
          {"kind": "code", "id": "a2", "title": "   ", "description": "", "language": "rust",
           "code": "y", "tags": [], "created_at": "2026-12-25T00:00:00Z", "updated_at": "2026-12-25T00:00:00Z"}
        ]}"#;
    assert!(import_json(&mut store, source).is_err());
    assert!(store.list(&CardFilter::default()).unwrap().is_empty());
}

#[test]
fn markdown_folder_round_trip_skips_duplicates() {
    let mut source = SqliteStore::open_in_memory().unwrap();
    create_card(&mut source, code_card("Read file", "let s = 1;", &[])).unwrap();
    let dir = temp_dir("md-export");
    assert_eq!(export_markdown_dir(&source, &dir).unwrap(), 1);

    let mut target = SqliteStore::open_in_memory().unwrap();
    let first = import_folder(&mut target, &dir).unwrap();
    assert_eq!(first.imported, 1);
    let second = import_folder(&mut target, &dir).unwrap();
    assert_eq!(second.imported, 0);
    assert_eq!(second.skipped, 1);

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn heuristics_pick_kind_for_untyped_documents() {
    let command = parse_document("```bash\ncargo build\n```\n", "build").unwrap();
    assert_eq!(command.kind(), CardKind::Command);

    let error = parse_document("Traceback (most recent call last):\n  boom\n", "trace").unwrap();
    assert_eq!(error.kind(), CardKind::Error);

    let checklist = parse_document("- [ ] write tests\n- [x] write code\n", "todo").unwrap();
    assert_eq!(checklist.kind(), CardKind::Checklist);

    let doc = parse_document("Reference: https://example.com/docs\n", "ref").unwrap();
    assert_eq!(doc.kind(), CardKind::Doc);

    let code = parse_document("```rust\nfn main() {}\n```\n", "main").unwrap();
    assert_eq!(code.kind(), CardKind::Code);
}

#[test]
fn frontmatter_tags_win_over_auto_tags() {
    let source = "---\ntitle: \"Gradle task\"\ntype: \"command\"\ntags: [\"build\"]\n---\n\n```bash\n./gradlew build\n```\n";
    let card = parse_document(source, "fallback").unwrap();
    assert_eq!(card.tags(), ["build".to_string()].as_slice());
}

#[test]
fn auto_tags_use_language_and_keywords() {
    let tags = auto_tags("rs", "git rebase then cargo test");
    assert!(tags.contains(&"rust".to_string()));
    assert!(tags.contains(&"git".to_string()));
    assert!(tags.contains(&"cargo".to_string()));
}
