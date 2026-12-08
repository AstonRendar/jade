use cucumber::{then, when};
use jade_notes::application::read_files_and_links::{ReadFilesAndLinks, ReadFilesAndLinksRequest};
use jade_notes::application::set_files_and_links::{SetFilesAndLinks, SetFilesAndLinksRequest};
use jade_notes::infrastructure::{FsNoteRepository, YamlDataFormat};
use jade_shared::application::use_case::UseCase;

use crate::world::NotesWorld;

#[when(
    expr = "new notes are set to go to the folder {string}, links to {string} and deleted files to {string}"
)]
fn the_files_and_links_settings_are_set(
    world: &mut NotesWorld,
    folder: String,
    link_format: String,
    trash: String,
) {
    SetFilesAndLinks::new(FsNoteRepository, YamlDataFormat)
        .execute(SetFilesAndLinksRequest {
            vault_root: world.root(),
            new_file_location: "folder".to_string(),
            new_file_folder: folder,
            link_format,
            markdown_links: false,
            attachment_folder: "/".to_string(),
            excluded: Vec::new(),
            trash,
        })
        .expect("the settings are changed");
}

#[then(expr = "new notes go to {string}, links are {string} and deleted files go to {string}")]
fn the_files_and_links_settings_are(
    world: &mut NotesWorld,
    location: String,
    link_format: String,
    trash: String,
) {
    let files = ReadFilesAndLinks::new(FsNoteRepository, YamlDataFormat)
        .execute(ReadFilesAndLinksRequest {
            vault_root: world.root(),
        })
        .expect("the settings are read");
    assert_eq!(
        (
            files.new_file_location().key(),
            files.link_format().key(),
            files.trash().key()
        ),
        (location.as_str(), link_format.as_str(), trash.as_str())
    );
}
