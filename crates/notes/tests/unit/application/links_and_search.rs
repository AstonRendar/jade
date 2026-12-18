use jade_notes::application::error::NotesError;
use jade_notes::application::find_backlinks::{FindBacklinks, FindBacklinksRequest};
use jade_notes::application::list_outgoing_links::{ListOutgoingLinks, ListOutgoingLinksRequest};
use jade_notes::application::resolve_links::{ResolveLinks, ResolveLinksRequest, ResolvedLink};
use jade_notes::application::search_notes::{SearchNotes, SearchNotesRequest, SearchOrder};
use jade_notes::domain::model::FileMetadata;
use jade_notes::domain::port::NoteRepositoryError;
use jade_notes::domain::service::Backlink;
use jade_notes::domain::value_object::Data;
use jade_shared::application::use_case::UseCase;

use crate::support::mocks::{MockDataFormat, MockNoteRepository};
use crate::support::mothers::{NoteMother, VAULT};

#[test]
fn resolves_each_requested_target() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    given_note_paths(&mut repository, vec![NoteMother::note("plan.md", "")]);

    // Act
    let resolved = ResolveLinks::new(repository).execute(ResolveLinksRequest {
        vault_root: VAULT.to_string(),
        targets: vec!["Plan".to_string(), "Missing".to_string()],
        from: None,
    });

    // Assert
    assert_eq!(
        resolved,
        Ok(vec![
            ResolvedLink {
                target: "Plan".to_string(),
                note: Some(NoteMother::path("plan.md")),
            },
            ResolvedLink {
                target: "Missing".to_string(),
                note: None,
            },
        ])
    );
}

#[test]
fn lists_the_outgoing_wikilinks_and_markdown_links_of_a_text() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    given_note_paths(
        &mut repository,
        vec![
            NoteMother::note("projects/plan.md", ""),
            NoteMother::note("projects/notes/ideas.md", ""),
        ],
    );

    // Act
    let links = ListOutgoingLinks::new(repository).execute(ListOutgoingLinksRequest {
        vault_root: VAULT.to_string(),
        from: "projects/today.md".to_string(),
        text: "[[Plan#Goals|the plan]] and [ideas](notes/My%20ideas.md), [[Plan]] again,\n\
               ![[photo.png]], [[Missing]] and `[[code]]`"
            .to_string(),
    });

    // Assert
    assert_eq!(
        links,
        Ok(vec![
            ResolvedLink {
                target: "Plan".to_string(),
                note: Some(NoteMother::path("projects/plan.md")),
            },
            ResolvedLink {
                target: "notes/My ideas.md".to_string(),
                note: None,
            },
            ResolvedLink {
                target: "Missing".to_string(),
                note: None,
            },
        ])
    );
}

#[test]
fn finds_backlinks_of_a_note() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    given_notes(
        &mut repository,
        vec![
            NoteMother::note("plan.md", ""),
            NoteMother::note("daily.md", "see [[plan]]"),
        ],
    );

    // Act
    let backlinks = FindBacklinks::new(repository).execute(FindBacklinksRequest {
        vault_root: VAULT.to_string(),
        path: "plan.md".to_string(),
    });

    // Assert
    assert_eq!(
        backlinks,
        Ok(vec![Backlink {
            source: NoteMother::path("daily.md"),
            line: 1,
            text: "see [[plan]]".to_string(),
        }])
    );
}

#[test]
fn rejects_blank_search_queries() {
    // Arrange
    let repository = MockNoteRepository::new();

    // Act
    let result = SearchNotes::new(repository, MockDataFormat::new()).execute(SearchNotesRequest {
        vault_root: VAULT.to_string(),
        query: "  ".to_string(),
        order: SearchOrder::FileName,
    });

    // Assert
    assert_eq!(result, Err(NotesError::EmptyQuery));
}

#[test]
fn searches_every_note() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    given_notes(&mut repository, vec![NoteMother::note("a.md", "jade")]);

    // Act
    let hits = SearchNotes::new(repository, MockDataFormat::new())
        .execute(SearchNotesRequest {
            vault_root: VAULT.to_string(),
            query: "jade".to_string(),
            order: SearchOrder::FileName,
        })
        .expect("search succeeds");

    // Assert
    assert_eq!(hits.len(), 1);
}

#[test]
fn skips_excluded_notes() {
    // Arrange
    let mut repository = MockNoteRepository::new();
    repository.expect_notes().return_once(|_| {
        Ok(vec![
            NoteMother::note("Archive/a.md", "jade"),
            NoteMother::note("b.md", "jade"),
        ])
    });
    repository
        .expect_read_text()
        .returning(|_, _| Ok("settings".to_string()));
    let mut format = MockDataFormat::new();
    format.expect_parse().returning(|_| {
        Ok(Data::Map(vec![(
            "userIgnoreFilters".to_string(),
            Data::List(vec![Data::Text("Archive/".to_string())]),
        )]))
    });

    // Act
    let hits = SearchNotes::new(repository, format)
        .execute(SearchNotesRequest {
            vault_root: VAULT.to_string(),
            query: "jade".to_string(),
            order: SearchOrder::FileName,
        })
        .expect("search succeeds");

    // Assert
    assert_eq!(
        hits.iter().map(|hit| hit.path.as_str()).collect::<Vec<_>>(),
        vec!["b.md"]
    );
}

#[test]
fn sorts_the_hits_by_name_or_by_modified_and_created_time() {
    // Arrange
    let orders = [
        SearchOrder::FileName,
        SearchOrder::FileNameReverse,
        SearchOrder::ModifiedNewest,
        SearchOrder::ModifiedOldest,
        SearchOrder::CreatedNewest,
        SearchOrder::CreatedOldest,
    ];

    // Act
    let found = orders.map(|order| {
        let mut repository = MockNoteRepository::new();
        given_notes(
            &mut repository,
            vec![
                NoteMother::note("b/Beta.md", "jade"),
                NoteMother::note("alpha.md", "jade"),
                NoteMother::note("Gamma.md", "jade"),
            ],
        );
        repository.expect_metadata().returning(|_, path| {
            let (created_ms, modified_ms) = match path.as_str() {
                "b/Beta.md" => (1, 30),
                "alpha.md" => (2, 10),
                _ => (3, 20),
            };
            Ok(FileMetadata {
                size: 0,
                created_ms,
                modified_ms,
            })
        });
        SearchNotes::new(repository, MockDataFormat::new())
            .execute(SearchNotesRequest {
                vault_root: VAULT.to_string(),
                query: "jade".to_string(),
                order,
            })
            .expect("search succeeds")
            .iter()
            .map(|hit| hit.path.as_str().to_string())
            .collect::<Vec<_>>()
    });

    // Assert
    assert_eq!(
        found,
        [
            ["alpha.md", "b/Beta.md", "Gamma.md"],
            ["Gamma.md", "b/Beta.md", "alpha.md"],
            ["b/Beta.md", "Gamma.md", "alpha.md"],
            ["alpha.md", "Gamma.md", "b/Beta.md"],
            ["Gamma.md", "alpha.md", "b/Beta.md"],
            ["b/Beta.md", "alpha.md", "Gamma.md"],
        ]
    );
}

fn given_notes(repository: &mut MockNoteRepository, notes: Vec<jade_notes::domain::model::Note>) {
    repository.expect_notes().return_once(move |_| Ok(notes));
    repository
        .expect_read_text()
        .returning(|_, path| Err(NoteRepositoryError::NotFound(path.clone())));
}

fn given_note_paths(
    repository: &mut MockNoteRepository,
    notes: Vec<jade_notes::domain::model::Note>,
) {
    let entries: Vec<_> = notes
        .into_iter()
        .map(|note| jade_notes::domain::model::VaultEntry {
            path: note.path().as_vault_path().clone(),
            kind: jade_notes::domain::model::EntryKind::Note,
        })
        .collect();
    repository.expect_list().return_once(move |_| Ok(entries));
}
