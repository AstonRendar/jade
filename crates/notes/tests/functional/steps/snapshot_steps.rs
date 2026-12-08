use cucumber::gherkin::Step;
use cucumber::{then, when};
use jade_notes::application::list_snapshots::{ListSnapshots, ListSnapshotsRequest};
use jade_notes::application::read_snapshot::{ReadSnapshot, ReadSnapshotRequest};
use jade_notes::application::take_snapshot::{TakeSnapshot, TakeSnapshotRequest};
use jade_shared::application::use_case::UseCase;

use super::link_steps::table_rows;
use crate::doubles::FixedClock;
use crate::world::NotesWorld;

const MINUTE: i64 = 60_000;

#[when(expr = "{string} is saved as {string} at minute {int}")]
fn is_saved_at_minute(world: &mut NotesWorld, path: String, content: String, minute: i64) {
    TakeSnapshot::new(world.snapshot_store(), FixedClock(minute * MINUTE))
        .execute(TakeSnapshotRequest {
            vault_root: world.root(),
            path,
            content,
        })
        .expect("the snapshot is considered");
}

#[then("the snapshots are:")]
fn the_snapshots_are(world: &mut NotesWorld, step: &Step) {
    let snapshots = ListSnapshots::new(world.snapshot_store())
        .execute(ListSnapshotsRequest {
            vault_root: world.root(),
        })
        .expect("the snapshots are listed");
    let actual: Vec<Vec<String>> = snapshots
        .iter()
        .map(|snapshot| {
            vec![
                snapshot.path().as_str().to_string(),
                (snapshot.taken_at() / MINUTE).to_string(),
            ]
        })
        .collect();
    assert_eq!(actual, table_rows(step));
}

#[then(expr = "the snapshot of {string} at minute {int} contains {string}")]
fn the_snapshot_contains(world: &mut NotesWorld, path: String, minute: i64, content: String) {
    let actual = ReadSnapshot::new(world.snapshot_store())
        .execute(ReadSnapshotRequest {
            vault_root: world.root(),
            path,
            taken_at: minute * MINUTE,
        })
        .expect("the snapshot is read");
    assert_eq!(actual, content);
}
