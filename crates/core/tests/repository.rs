use dev_vault_core::domain::{
    Card, CardFilter, CardKind, Checklist, ChecklistItem, CodeCard, CommandEntry, DocLink,
    ErrorSolution, current_timestamp,
};
use dev_vault_core::repositories::{CardRepository, TagRepository};
use dev_vault_core::sqlite::SqliteStore;
use dev_vault_core::CoreError;

fn store() -> SqliteStore {
    SqliteStore::open_in_memory().expect("open in-memory store")
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn code(id: &str, title: &str, body: &str, tags: &[&str]) -> Card {
    let now = current_timestamp();
    Card::Code(CodeCard {
        id: id.into(),
        title: title.into(),
        description: String::new(),
        language: "rust".into(),
        code: body.into(),
        tags: strings(tags),
        created_at: now,
        updated_at: now,
    })
}

fn command(id: &str, title: &str, cmd: &str, tags: &[&str]) -> Card {
    let now = current_timestamp();
    Card::Command(CommandEntry {
        id: id.into(),
        title: title.into(),
        description: String::new(),
        command: cmd.into(),
        shell: "bash".into(),
        tags: strings(tags),
        created_at: now,
        updated_at: now,
    })
}

fn error(id: &str, title: &str, text: &str, tags: &[&str]) -> Card {
    let now = current_timestamp();
    Card::Error(ErrorSolution {
        id: id.into(),
        title: title.into(),
        description: String::new(),
        error_text: text.into(),
        solution: String::new(),
        tags: strings(tags),
        created_at: now,
        updated_at: now,
    })
}

fn doc(id: &str, title: &str, url: &str) -> Card {
    let now = current_timestamp();
    Card::Doc(DocLink {
        id: id.into(),
        title: title.into(),
        description: String::new(),
        url: url.into(),
        notes: String::new(),
        tags: Vec::new(),
        created_at: now,
        updated_at: now,
    })
}

fn checklist(id: &str, title: &str, items: &[&str], tags: &[&str]) -> Card {
    let now = current_timestamp();
    Card::Checklist(Checklist {
        id: id.into(),
        title: title.into(),
        description: String::new(),
        items: items
            .iter()
            .enumerate()
            .map(|(i, text)| ChecklistItem {
                id: format!("{id}-{i}"),
                position: i as i64,
                text: text.to_string(),
                done: false,
            })
            .collect(),
        tags: strings(tags),
        created_at: now,
        updated_at: now,
    })
}

fn count(store: &SqliteStore, sql: &str) -> i64 {
    store
        .connection()
        .query_row(sql, [], |row| row.get(0))
        .expect("count query")
}

#[test]
fn crud_roundtrip_for_code_card() {
    let mut s = store();
    let card = code("c1", "Hello", "fn main() {}", &["rust"]);
    s.insert(&card).unwrap();
    assert_eq!(s.get(CardKind::Code, "c1").unwrap(), Some(card.clone()));

    let mut renamed = card.clone();
    if let Card::Code(c) = &mut renamed {
        c.title = "Renamed".into();
        c.code = "fn main() { println!(\"hi\"); }".into();
    }
    s.update(&renamed).unwrap();
    assert_eq!(s.get(CardKind::Code, "c1").unwrap(), Some(renamed));

    s.delete(CardKind::Code, "c1").unwrap();
    assert_eq!(s.get(CardKind::Code, "c1").unwrap(), None);
}

#[test]
fn all_kinds_roundtrip() {
    let mut s = store();
    let cards = vec![
        code("a", "snippet", "x", &[]),
        command("b", "cmd", "git status", &["git"]),
        error("c", "err", "E0382 moved value", &["rust"]),
        doc("d", "docs", "https://example.com", &[]),
        checklist("e", "release", &["build", "tag"], &["ops"]),
    ];
    for card in &cards {
        s.insert(card).unwrap();
    }
    for card in &cards {
        assert_eq!(s.get(card.kind(), card.id()).unwrap().as_ref(), Some(card));
    }
}

#[test]
fn update_missing_card_is_not_found() {
    let mut s = store();
    let err = s.update(&code("nope", "x", "", &[])).unwrap_err();
    assert!(matches!(err, CoreError::NotFound(_)));
}

#[test]
fn delete_missing_card_is_not_found() {
    let mut s = store();
    let err = s.delete(CardKind::Doc, "nope").unwrap_err();
    assert!(matches!(err, CoreError::NotFound(_)));
}

#[test]
fn tags_add_and_remove_on_update() {
    let mut s = store();
    s.insert(&code("c1", "t", "", &["rust", "sql"])).unwrap();
    assert_eq!(
        s.get(CardKind::Code, "c1").unwrap().unwrap().tags(),
        &strings(&["rust", "sql"])[..]
    );

    s.update(&code("c1", "t", "", &["rust", "async"])).unwrap();
    assert_eq!(
        s.get(CardKind::Code, "c1").unwrap().unwrap().tags(),
        &strings(&["async", "rust"])[..]
    );

    s.update(&code("c1", "t", "", &[])).unwrap();
    assert!(s.get(CardKind::Code, "c1").unwrap().unwrap().tags().is_empty());
}

#[test]
fn list_tags_is_sorted_and_unique() {
    let mut s = store();
    s.insert(&code("c1", "a", "", &["zeta", "alpha"])).unwrap();
    s.insert(&command("c2", "b", "", &["alpha"])).unwrap();
    let names: Vec<String> = s.list_tags().unwrap().into_iter().map(|t| t.name).collect();
    assert_eq!(names, strings(&["alpha", "zeta"]));
}

#[test]
fn search_by_text_is_case_insensitive() {
    let mut s = store();
    s.insert(&code("c1", "parser", "needle in the body", &[])).unwrap();
    s.insert(&code("c2", "other", "nothing here", &[])).unwrap();
    let hits = s.search("NEEDLE").unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id(), "c1");
}

#[test]
fn search_treats_wildcards_literally() {
    let mut s = store();
    s.insert(&code("p", "100% done", "", &[])).unwrap();
    s.insert(&code("q", "1000 items", "", &[])).unwrap();
    s.insert(&code("r", "under_score", "", &[])).unwrap();
    s.insert(&code("t", "underscore", "", &[])).unwrap();

    let percent: Vec<String> = s.search("100%").unwrap().iter().map(|c| c.id().to_string()).collect();
    assert_eq!(percent, vec!["p".to_string()]);

    let underscore: Vec<String> = s.search("under_").unwrap().iter().map(|c| c.id().to_string()).collect();
    assert_eq!(underscore, vec!["r".to_string()]);
}

#[test]
fn search_reaches_checklist_items() {
    let mut s = store();
    s.insert(&checklist("k1", "release", &["bump version", "publish crate"], &[])).unwrap();
    let hits = s.search("publish").unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id(), "k1");
}

#[test]
fn list_by_tag_spans_kinds_and_filters_by_kind() {
    let mut s = store();
    s.insert(&code("same", "a", "", &["rust"])).unwrap();
    s.insert(&command("same", "b", "", &["rust"])).unwrap();
    s.insert(&error("e1", "c", "", &["linux"])).unwrap();

    let rust = s.list_by_tag("rust").unwrap();
    assert_eq!(rust.len(), 2);
    let kinds: Vec<CardKind> = rust.iter().map(|c| c.kind()).collect();
    assert!(kinds.contains(&CardKind::Code));
    assert!(kinds.contains(&CardKind::Command));

    let only_commands = s
        .list(&CardFilter {
            kind: Some(CardKind::Command),
            tag: Some("rust".into()),
            text: None,
        })
        .unwrap();
    assert_eq!(only_commands.len(), 1);
    assert_eq!(only_commands[0].kind(), CardKind::Command);
}

#[test]
fn checklist_items_keep_order() {
    let mut s = store();
    s.insert(&checklist("k1", "steps", &["first", "second", "third"], &[])).unwrap();
    let card = s.get(CardKind::Checklist, "k1").unwrap().unwrap();
    let texts: Vec<String> = match card {
        Card::Checklist(list) => list.items.into_iter().map(|i| i.text).collect(),
        _ => unreachable!(),
    };
    assert_eq!(texts, strings(&["first", "second", "third"]));
}

#[test]
fn deleting_checklist_cascades_items_and_tag_links() {
    let mut s = store();
    s.insert(&checklist("k1", "steps", &["a", "b"], &["ops"])).unwrap();
    assert_eq!(count(&s, "SELECT COUNT(*) FROM checklist_item"), 2);
    assert_eq!(count(&s, "SELECT COUNT(*) FROM card_tag WHERE card_kind = 'checklist'"), 1);

    s.delete(CardKind::Checklist, "k1").unwrap();
    assert_eq!(count(&s, "SELECT COUNT(*) FROM checklist_item"), 0);
    assert_eq!(count(&s, "SELECT COUNT(*) FROM card_tag"), 0);
}

#[test]
fn deleting_code_card_removes_only_its_tag_links() {
    let mut s = store();
    s.insert(&code("same", "a", "", &["rust"])).unwrap();
    s.insert(&command("same", "b", "", &["rust"])).unwrap();
    s.delete(CardKind::Code, "same").unwrap();
    assert_eq!(count(&s, "SELECT COUNT(*) FROM card_tag WHERE card_kind = 'code'"), 0);
    assert_eq!(count(&s, "SELECT COUNT(*) FROM card_tag WHERE card_kind = 'command'"), 1);
}

#[test]
fn insert_rolls_back_on_invalid_tag() {
    let mut s = store();
    let bad = code("c1", "title", "", &["ok", "   "]);
    let err = s.insert(&bad).unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)));

    assert_eq!(s.get(CardKind::Code, "c1").unwrap(), None);
    assert_eq!(count(&s, "SELECT COUNT(*) FROM code_card"), 0);
    assert_eq!(count(&s, "SELECT COUNT(*) FROM tag"), 0);
    assert_eq!(count(&s, "SELECT COUNT(*) FROM card_tag"), 0);
}

#[test]
fn update_rolls_back_on_invalid_tag() {
    let mut s = store();
    s.insert(&code("c1", "original", "", &["rust"])).unwrap();

    let err = s.update(&code("c1", "changed", "", &["   "])).unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)));

    let card = s.get(CardKind::Code, "c1").unwrap().unwrap();
    assert_eq!(card.tags(), &strings(&["rust"])[..]);
    match card {
        Card::Code(c) => assert_eq!(c.title, "original"),
        _ => unreachable!(),
    }
}

#[test]
fn foreign_keys_are_enforced() {
    let s = store();
    let result = s.connection().execute(
        "INSERT INTO checklist_item (id, checklist_id, position, text, done) \
         VALUES ('x', 'missing', 0, 'text', 0)",
        [],
    );
    assert!(result.is_err());
}

#[test]
fn doc_card_is_stored_and_retrieved() {
    let mut s = store();
    s.insert(&doc("d1", "Serde", "https://serde.rs")).unwrap();
    let hits = s.list(&CardFilter { kind: Some(CardKind::Doc), ..Default::default() }).unwrap();
    assert_eq!(hits.len(), 1);
}
