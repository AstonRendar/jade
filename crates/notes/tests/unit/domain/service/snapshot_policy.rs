use jade_notes::domain::service::SnapshotPolicy;

const MINUTE: i64 = 60_000;
const DAY: i64 = 24 * 60 * MINUTE;

#[test]
fn takes_the_first_snapshot_of_a_note() {
    // Arrange
    let policy = SnapshotPolicy::default();

    // Act
    let due = policy.is_due(None, 0);

    // Assert
    assert!(due);
}

#[test]
fn waits_five_minutes_between_snapshots() {
    // Arrange
    let policy = SnapshotPolicy::default();

    // Act
    let early = policy.is_due(Some(0), 5 * MINUTE - 1);
    let due = policy.is_due(Some(0), 5 * MINUTE);

    // Assert
    assert!(!early);
    assert!(due);
}

#[test]
fn keeps_snapshots_for_seven_days() {
    // Arrange
    let policy = SnapshotPolicy::default();

    // Act
    let kept = policy.is_expired(0, 7 * DAY);
    let expired = policy.is_expired(0, 7 * DAY + 1);

    // Assert
    assert!(!kept);
    assert!(expired);
}
