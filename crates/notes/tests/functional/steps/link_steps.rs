use cucumber::gherkin::Step;
use cucumber::{then, when};
use jade_notes::application::find_backlinks::{FindBacklinks, FindBacklinksRequest};
use jade_notes::application::find_outgoing_mentions::{
    FindOutgoingMentions, FindOutgoingMentionsRequest,
};
use jade_notes::application::find_unlinked_mentions::{
    FindUnlinkedMentions, FindUnlinkedMentionsRequest,
};
use jade_notes::application::follow_link::{FollowLink, FollowLinkRequest};
use jade_notes::application::link_mention::{LinkMention, LinkMentionRequest};
use jade_notes::application::list_outgoing_links::{ListOutgoingLinks, ListOutgoingLinksRequest};
use jade_notes::application::resolve_links::{ResolveLinks, ResolveLinksRequest};
use jade_notes::application::write_link::{WriteLink, WriteLinkRequest};
use jade_notes::infrastructure::{FsNoteRepository, YamlDataFormat};
use jade_shared::application::use_case::UseCase;

use crate::world::NotesWorld;

#[when(expr = "the link {string} is followed")]
fn a_link_is_followed(world: &mut NotesWorld, target: String) {
    follow(world, target, None);
}

#[when(expr = "the link {string} is followed from {string}")]
fn a_link_is_followed_from(world: &mut NotesWorld, target: String, from: String) {
    follow(world, target, Some(from));
}

fn follow(world: &mut NotesWorld, target: String, from: Option<String>) {
    let result = FollowLink::new(FsNoteRepository, YamlDataFormat).execute(FollowLinkRequest {
        vault_root: world.root(),
        target,
        from,
    });
    world.followed = world.record(result);
}

#[then(expr = "the followed note is {string}")]
fn the_followed_note_is(world: &mut NotesWorld, path: String) {
    assert_eq!(followed(world).note.as_str(), path);
}

#[then("no note was created")]
fn no_note_was_created(world: &mut NotesWorld) {
    assert!(!followed(world).created);
}

#[then("a note was created")]
fn a_note_was_created(world: &mut NotesWorld) {
    assert!(followed(world).created);
}

#[when(expr = "the backlinks of {string} are requested")]
fn backlinks_are_requested(world: &mut NotesWorld, path: String) {
    world.backlinks = FindBacklinks::new(FsNoteRepository)
        .execute(FindBacklinksRequest {
            vault_root: world.root(),
            path,
        })
        .expect("backlinks are found");
}

#[then("the backlinks are:")]
fn the_backlinks_are(world: &mut NotesWorld, step: &Step) {
    let actual: Vec<Vec<String>> = world
        .backlinks
        .iter()
        .map(|b| {
            vec![
                b.source.as_str().to_string(),
                b.line.to_string(),
                b.text.clone(),
            ]
        })
        .collect();
    assert_eq!(actual, table_rows(step));
}

#[when(expr = "the links {string} are resolved")]
fn links_are_resolved(world: &mut NotesWorld, targets: String) {
    world.resolved = ResolveLinks::new(FsNoteRepository)
        .execute(ResolveLinksRequest {
            vault_root: world.root(),
            targets: targets.split(", ").map(str::to_string).collect(),
            from: None,
        })
        .expect("links are resolved");
}

#[when(expr = "the outgoing links of {string} are listed for {string}")]
fn outgoing_links_are_listed(world: &mut NotesWorld, from: String, text: String) {
    world.resolved = ListOutgoingLinks::new(FsNoteRepository)
        .execute(ListOutgoingLinksRequest {
            vault_root: world.root(),
            from,
            text,
        })
        .expect("outgoing links are listed");
}

#[then(expr = "{string} resolves to {string}")]
fn resolves_to(world: &mut NotesWorld, target: String, path: String) {
    assert_eq!(resolution(world, &target), Some(path));
}

#[then(expr = "{string} does not resolve")]
fn does_not_resolve(world: &mut NotesWorld, target: String) {
    assert_eq!(resolution(world, &target), None);
}

pub fn table_rows(step: &Step) -> Vec<Vec<String>> {
    step.table
        .as_ref()
        .expect("step has a table")
        .rows
        .iter()
        .skip(1)
        .map(|row| row.iter().map(|cell| cell.trim().to_string()).collect())
        .collect()
}

fn followed(world: &NotesWorld) -> &jade_notes::application::follow_link::FollowedLink {
    world.followed.as_ref().expect("a link was followed")
}

fn resolution(world: &NotesWorld, target: &str) -> Option<String> {
    world
        .resolved
        .iter()
        .find(|resolved| resolved.target == target)
        .expect("target was resolved")
        .note
        .as_ref()
        .map(|note| note.as_str().to_string())
}

#[when(expr = "the unlinked mentions of {string} are requested")]
fn unlinked_mentions_are_requested(world: &mut NotesWorld, path: String) {
    world.mentions = FindUnlinkedMentions::new(FsNoteRepository, YamlDataFormat)
        .execute(FindUnlinkedMentionsRequest {
            vault_root: world.root(),
            path: path.clone(),
        })
        .expect("mentions are found");
    world.mentioned = Some(path);
}

#[then("the unlinked mentions are:")]
fn the_unlinked_mentions_are(world: &mut NotesWorld, step: &Step) {
    let actual: Vec<Vec<String>> = world
        .mentions
        .iter()
        .map(|mention| {
            vec![
                mention.source.as_str().to_string(),
                mention.line.to_string(),
                mention.text.clone(),
            ]
        })
        .collect();
    assert_eq!(actual, table_rows(step));
}

#[when(expr = "the unlinked mention {int} is linked")]
fn the_unlinked_mention_is_linked(world: &mut NotesWorld, position: usize) {
    let mention = world.mentions[position - 1].clone();
    let result = LinkMention::new(FsNoteRepository, YamlDataFormat).execute(LinkMentionRequest {
        vault_root: world.root(),
        source: mention.source.as_str().to_string(),
        target: world.mentioned.clone().expect("mentions were requested"),
        start: mention.span.start,
    });
    world.linked = world.record(result);
}

#[then("the mention was not linked")]
fn the_mention_was_not_linked(world: &mut NotesWorld) {
    assert_eq!(world.linked, Some(false));
}

#[when(expr = "the outgoing mentions of {string} with the text {string} are requested")]
fn outgoing_mentions_are_requested(world: &mut NotesWorld, path: String, content: String) {
    world.outgoing = FindOutgoingMentions::new(FsNoteRepository, YamlDataFormat)
        .execute(FindOutgoingMentionsRequest {
            vault_root: world.root(),
            path,
            content,
        })
        .expect("mentions are found");
}

#[then("the outgoing mentions are:")]
fn the_outgoing_mentions_are(world: &mut NotesWorld, step: &Step) {
    let actual: Vec<Vec<String>> = world
        .outgoing
        .iter()
        .map(|outgoing| {
            vec![
                outgoing.target.as_str().to_string(),
                outgoing.text.clone(),
                outgoing.link.clone(),
            ]
        })
        .collect();
    assert_eq!(actual, table_rows(step));
}

#[then(expr = "a new link from {string} to {string} is {string}")]
fn a_new_link_is(world: &mut NotesWorld, from: String, target: String, link: String) {
    let written = WriteLink::new(FsNoteRepository, YamlDataFormat)
        .execute(WriteLinkRequest {
            vault_root: world.root(),
            from,
            target,
            embed: false,
        })
        .expect("the link is written");
    assert_eq!(written, link);
}
