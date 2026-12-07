use jade_notes::application::error::NotesError;
use jade_notes::application::list_snapshots::{ListSnapshots, ListSnapshotsRequest};
use jade_notes::application::read_snapshot::{ReadSnapshot, ReadSnapshotRequest};
use jade_notes::application::take_snapshot::{TakeSnapshot, TakeSnapshotRequest};
use jade_notes::domain::model::Snapshot;
use jade_notes::domain::port::SnapshotStoreError;
use jade_shared::application::use_case::UseCase;
use mockall::predicate::eq;

use crate::support::mocks::{FixedClock, MockSnapshotStore, NOW};
use crate::support::mothers::{NoteMother, VAULT};

const MINUTE: i64 = 60_000;
const DAY: i64 = 24 * 60 * MINUTE;

#[test]
fn takes_the_first_snapshot_of_a_note() {
    // Arrange
    let mut store = MockSnapshotStore::new();
    given_snapshots_taken_at(&mut store, &[]);
    expect_a_snapshot_saved(&mut store, "new");

    // Act
    let taken = take(store, "new");

    // Assert
    assert_eq!(taken, Ok(true));
}

#[test]
fn skips_a_snapshot_taken_less_than_five_minutes_ago() {
    // Arrange
    let mut store = MockSnapshotStore::new();
    given_snapshots_taken_at(&mut store, &[NOW - MINUTE]);
    store.expect_save().never();

    // Act
    let taken = take(store, "new");

    // Assert
    assert_eq!(taken, Ok(false));
}

#[test]
fn skips_a_snapshot_when_the_note_did_not_change() {
    // Arrange
    let mut store = MockSnapshotStore::new();
    given_snapshots_taken_at(&mut store, &[NOW - 20 * MINUTE, NOW - 10 * MINUTE]);
    given_the_snapshot_contains(&mut store, NOW - 10 * MINUTE, "same");
    store.expect_save().never();

    // Act
    let taken = take(store, "same");

    // Assert
    assert_eq!(taken, Ok(false));
}

#[test]
fn takes_a_snapshot_when_the_note_changed() {
    // Arrange
    let mut store = MockSnapshotStore::new();
    given_snapshots_taken_at(&mut store, &[NOW - 10 * MINUTE]);
    given_the_snapshot_contains(&mut store, NOW - 10 * MINUTE, "old");
    expect_a_snapshot_saved(&mut store, "new");

    // Act
    let taken = take(store, "new");

    // Assert
    assert_eq!(taken, Ok(true));
}

#[test]
fn deletes_snapshots_older_than_seven_days() {
    // Arrange
    let mut store = MockSnapshotStore::new();
    given_snapshots_taken_at(&mut store, &[NOW - 8 * DAY]);
    store
        .expect_delete()
        .with(eq(NoteMother::root()), eq(snapshot(NOW - 8 * DAY)))
        .times(1)
        .returning(|_, _| Ok(()));
    expect_a_snapshot_saved(&mut store, "new");

    // Act
    let taken = take(store, "new");

    // Assert
    assert_eq!(taken, Ok(true));
}

#[test]
fn lists_snapshots_by_note_and_newest_first() {
    // Arrange
    let mut store = MockSnapshotStore::new();
    store.expect_list().returning(|_| {
        Ok(vec![
            Snapshot::new(NoteMother::path("b.md"), 1),
            Snapshot::new(NoteMother::path("a.md"), 1),
            Snapshot::new(NoteMother::path("a.md"), 2),
        ])
    });

    // Act
    let snapshots = ListSnapshots::new(store).execute(ListSnapshotsRequest {
        vault_root: VAULT.to_string(),
    });

    // Assert
    assert_eq!(
        snapshots,
        Ok(vec![
            Snapshot::new(NoteMother::path("a.md"), 2),
            Snapshot::new(NoteMother::path("a.md"), 1),
            Snapshot::new(NoteMother::path("b.md"), 1),
        ])
    );
}

#[test]
fn reads_a_snapshot() {
    // Arrange
    let mut store = MockSnapshotStore::new();
    given_the_snapshot_contains(&mut store, 5, "old");

    // Act
    let content = ReadSnapshot::new(store).execute(read_request(5));

    // Assert
    assert_eq!(content, Ok("old".to_string()));
}

#[test]
fn reports_a_missing_snapshot() {
    // Arrange
    let mut store = MockSnapshotStore::new();
    store
        .expect_read()
        .returning(|_, _| Err(SnapshotStoreError::NotFound));

    // Act
    let content = ReadSnapshot::new(store).execute(read_request(5));

    // Assert
    assert_eq!(content, Err(NotesError::SnapshotNotFound));
}

fn take(store: MockSnapshotStore, content: &str) -> Result<bool, NotesError> {
    TakeSnapshot::new(store, FixedClock(NOW)).execute(TakeSnapshotRequest {
        vault_root: VAULT.to_string(),
        path: "ideas.md".to_string(),
        content: content.to_string(),
    })
}

fn read_request(taken_at: i64) -> ReadSnapshotRequest {
    ReadSnapshotRequest {
        vault_root: VAULT.to_string(),
        path: "ideas.md".to_string(),
        taken_at,
    }
}

fn given_snapshots_taken_at(store: &mut MockSnapshotStore, times: &[i64]) {
    let snapshots: Vec<Snapshot> = times.iter().map(|time| snapshot(*time)).collect();
    store
        .expect_list_of()
        .with(eq(NoteMother::root()), eq(NoteMother::path("ideas.md")))
        .returning(move |_, _| Ok(snapshots.clone()));
}

fn given_the_snapshot_contains(store: &mut MockSnapshotStore, taken_at: i64, content: &str) {
    let content = content.to_string();
    store
        .expect_read()
        .with(eq(NoteMother::root()), eq(snapshot(taken_at)))
        .returning(move |_, _| Ok(content.clone()));
}

fn expect_a_snapshot_saved(store: &mut MockSnapshotStore, content: &str) {
    store
        .expect_save()
        .with(
            eq(NoteMother::root()),
            eq(snapshot(NOW)),
            eq(content.to_string()),
        )
        .times(1)
        .returning(|_, _, _| Ok(()));
}

fn snapshot(taken_at: i64) -> Snapshot {
    Snapshot::new(NoteMother::path("ideas.md"), taken_at)
}
