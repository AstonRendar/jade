use cucumber::{then, when};
use jade_notes::application::read_editor_settings::{
    ReadEditorSettings, ReadEditorSettingsRequest,
};
use jade_notes::application::set_editor_setting::{SetEditorSetting, SetEditorSettingRequest};
use jade_notes::infrastructure::{FsNoteRepository, YamlDataFormat};
use jade_shared::application::use_case::UseCase;

use crate::world::NotesWorld;

#[when(expr = "the editor setting {string} is turned {string}")]
fn the_editor_setting_is_turned(world: &mut NotesWorld, key: String, state: String) {
    SetEditorSetting::new(FsNoteRepository, YamlDataFormat)
        .execute(SetEditorSettingRequest {
            vault_root: world.root(),
            key,
            enabled: state == "on",
        })
        .expect("the setting is changed");
}

#[then(expr = "live preview is {string}")]
fn live_preview_is(world: &mut NotesWorld, state: String) {
    let settings = ReadEditorSettings::new(FsNoteRepository, YamlDataFormat)
        .execute(ReadEditorSettingsRequest {
            vault_root: world.root(),
        })
        .expect("the settings are read");
    assert_eq!(settings.live_preview(), state == "on");
}

#[then(expr = "spellcheck is {string} and Vim keys are {string}")]
fn the_editor_settings_are(world: &mut NotesWorld, spellcheck: String, vim: String) {
    let settings = ReadEditorSettings::new(FsNoteRepository, YamlDataFormat)
        .execute(ReadEditorSettingsRequest {
            vault_root: world.root(),
        })
        .expect("the settings are read");
    assert_eq!(
        (settings.spellcheck(), settings.vim_mode()),
        (spellcheck == "on", vim == "on")
    );
}
