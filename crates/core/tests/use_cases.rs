use dev_vault_core::domain::{Card, CardFilter, CardKind, Checklist, ChecklistItem, CodeCard, current_timestamp};
use dev_vault_core::sqlite::SqliteStore;
use dev_vault_core::use_cases::{
    create_card, delete_card, get_card, list_cards, list_tags, search_cards, update_card,
};
use dev_vault_core::CoreError;

fn store() -> SqliteStore {
    SqliteStore::open_in_memory().expect("open in-memory store")
}

fn new_code(title: &str, body: &str, tags: &[&str]) -> Card {
    let now = current_timestamp();
    Card::Code(CodeCard {
        id: String::new(),
        title: title.into(),
        description: String::new(),
        language: "rust".into(),
        code: body.into(),
        tags: tags.iter().map(|t| t.to_string()).collect(),
        created_at: now,
        updated_at: now,
    })
}

#[test]
fn create_assigns_id_trims_and_normalizes_tags() {
    let mut s = store();
    let created = create_card(&mut s, new_code("  Hello  ", "x", &[" Rust ", "rust", "", "SQL"])).unwrap();

    assert!(!created.id().is_empty());
    assert_eq!(created.tags(), &["rust".to_string(), "sql".to_string()][..]);
    assert_eq!(created.created_at(), created.updated_at());
    match &created {
        Card::Code(c) => assert_eq!(c.title, "Hello"),
        _ => unreachable!(),
    }

    let fetched = get_card(&s, CardKind::Code, created.id()).unwrap();
    assert_eq!(fetched, Some(created));
}

#[test]
fn create_rejects_blank_title() {
    let mut s = store();
    let err = create_card(&mut s, new_code("   ", "x", &[])).unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)));
    assert!(list_cards(&s, CardFilter::default()).unwrap().is_empty());
}

#[test]
fn update_keeps_id_and_created_at() {
    let mut s = store();
    let created = create_card(&mut s, new_code("first", "x", &["a"])).unwrap();

    let mut edited = created.clone();
    if let Card::Code(c) = &mut edited {
        c.title = "second".into();
        c.created_at = current_timestamp();
    }
    let updated = update_card(&mut s, edited).unwrap();

    assert_eq!(updated.id(), created.id());
    assert_eq!(updated.created_at(), created.created_at());
    assert!(updated.updated_at() >= created.updated_at());
    let stored = get_card(&s, CardKind::Code, created.id()).unwrap().unwrap();
    assert_eq!(stored, updated);
}

#[test]
fn update_missing_card_is_not_found() {
    let mut s = store();
    let mut ghost = new_code("ghost", "", &[]);
    if let Card::Code(c) = &mut ghost {
        c.id = "does-not-exist".into();
    }
    let err = update_card(&mut s, ghost).unwrap_err();
    assert!(matches!(err, CoreError::NotFound(_)));
}

#[test]
fn delete_then_get_returns_none() {
    let mut s = store();
    let created = create_card(&mut s, new_code("gone", "x", &[])).unwrap();
    delete_card(&mut s, CardKind::Code, created.id()).unwrap();
    assert_eq!(get_card(&s, CardKind::Code, created.id()).unwrap(), None);
}

#[test]
fn search_finds_matching_cards_only() {
    let mut s = store();
    create_card(&mut s, new_code("parser", "tokenize the needle", &[])).unwrap();
    create_card(&mut s, new_code("other", "nothing", &[])).unwrap();

    let hits = search_cards(&s, "  needle  ").unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].kind(), CardKind::Code);
}

#[test]
fn blank_search_lists_everything() {
    let mut s = store();
    create_card(&mut s, new_code("a", "", &[])).unwrap();
    create_card(&mut s, new_code("b", "", &[])).unwrap();
    assert_eq!(search_cards(&s, "   ").unwrap().len(), 2);
}

#[test]
fn list_tags_reports_created_tags() {
    let mut s = store();
    create_card(&mut s, new_code("a", "", &["rust", "async"])).unwrap();
    let names: Vec<String> = list_tags(&s).unwrap().into_iter().map(|t| t.name).collect();
    assert_eq!(names, vec!["async".to_string(), "rust".to_string()]);
}

#[test]
fn checklist_items_get_ids_and_positions() {
    let mut s = store();
    let now = current_timestamp();
    let list = Card::Checklist(Checklist {
        id: String::new(),
        title: "release".into(),
        description: String::new(),
        items: vec![
            ChecklistItem { id: String::new(), position: 9, text: "  build  ".into(), done: false },
            ChecklistItem { id: String::new(), position: 9, text: "tag".into(), done: true },
        ],
        tags: Vec::new(),
        created_at: now,
        updated_at: now,
    });
    let created = create_card(&mut s, list).unwrap();
    match created {
        Card::Checklist(c) => {
            assert_eq!(c.items.len(), 2);
            assert_eq!(c.items[0].position, 0);
            assert_eq!(c.items[1].position, 1);
            assert_eq!(c.items[0].text, "build");
            assert_ne!(c.items[0].id, c.items[1].id);
            assert!(!c.items[0].id.is_empty());
        }
        _ => unreachable!(),
    }
}

#[test]
fn checklist_item_with_blank_text_is_rejected() {
    let mut s = store();
    let now = current_timestamp();
    let list = Card::Checklist(Checklist {
        id: String::new(),
        title: "release".into(),
        description: String::new(),
        items: vec![ChecklistItem { id: String::new(), position: 0, text: " ".into(), done: false }],
        tags: Vec::new(),
        created_at: now,
        updated_at: now,
    });
    let err = create_card(&mut s, list).unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)));
}

#[test]
fn list_filters_by_kind_and_tag() {
    let mut s = store();
    create_card(&mut s, new_code("a", "", &["rust"])).unwrap();
    create_card(&mut s, new_code("b", "", &["go"])).unwrap();

    let rust = list_cards(&s, CardFilter { tag: Some(" RUST ".into()), ..Default::default() }).unwrap();
    assert_eq!(rust.len(), 1);

    let commands = list_cards(&s, CardFilter { kind: Some(CardKind::Command), ..Default::default() }).unwrap();
    assert!(commands.is_empty());
}
