use jade_notes::domain::value_object::{
    Data, FilesAndLinks, LinkFormat, NewFileLocation, TrashOption, VaultPath,
};

#[test]
fn reads_obsidian_defaults_when_nothing_is_set() {
    // Arrange
    let settings = Data::Null;

    // Act
    let files = FilesAndLinks::from_settings(&settings);

    // Assert
    assert_eq!(files.new_file_location(), &NewFileLocation::Root);
    assert_eq!(files.link_format(), LinkFormat::Shortest);
    assert!(!files.markdown_links());
    assert_eq!(files.attachment_folder(), "/");
    assert!(files.excluded().is_empty());
    assert_eq!(files.trash(), TrashOption::System);
}

#[test]
fn reads_every_files_and_links_setting() {
    // Arrange
    let settings = Data::Map(vec![
        text("newFileLocation", "folder"),
        text("newFileFolderPath", "Inbox/"),
        text("newLinkFormat", "relative"),
        ("useMarkdownLinks".to_string(), Data::Boolean(true)),
        text("attachmentFolderPath", "./adjuntos"),
        (
            "userIgnoreFilters".to_string(),
            Data::List(vec![Data::Text("Archive/".to_string()), Data::Number(3.0)]),
        ),
        text("trashOption", "local"),
    ]);

    // Act
    let files = FilesAndLinks::from_settings(&settings);

    // Assert
    assert_eq!(
        files.new_file_location(),
        &NewFileLocation::Folder(VaultPath::parse("Inbox").expect("valid"))
    );
    assert_eq!(files.link_format(), LinkFormat::Relative);
    assert!(files.markdown_links());
    assert_eq!(files.attachment_folder(), "./adjuntos");
    assert_eq!(files.excluded(), ["Archive/".to_string()]);
    assert_eq!(files.trash(), TrashOption::Local);
}

#[test]
fn falls_back_to_defaults_for_unknown_values() {
    // Arrange
    let settings = Data::Map(vec![
        text("newFileLocation", "folder"),
        text("newFileFolderPath", "../out"),
        text("newLinkFormat", "fancy"),
        text("trashOption", "shredder"),
    ]);

    // Act
    let files = FilesAndLinks::from_settings(&settings);

    // Assert
    assert_eq!(files.new_file_location(), &NewFileLocation::Root);
    assert_eq!(files.link_format(), LinkFormat::Shortest);
    assert_eq!(files.trash(), TrashOption::System);
}

#[test]
fn parses_new_file_locations_like_obsidian() {
    // Arrange
    let cases = [
        ("root", ""),
        ("current", ""),
        ("folder", "/Inbox/"),
        ("folder", ""),
        ("elsewhere", ""),
    ];

    // Act
    let locations: Vec<_> = cases
        .iter()
        .map(|(location, folder)| NewFileLocation::parse(location, folder))
        .collect();

    // Assert
    assert_eq!(
        locations,
        vec![
            Some(NewFileLocation::Root),
            Some(NewFileLocation::CurrentFolder),
            Some(NewFileLocation::Folder(
                VaultPath::parse("Inbox").expect("valid")
            )),
            Some(NewFileLocation::Root),
            None,
        ]
    );
}

#[test]
fn places_new_notes_where_the_location_says() {
    // Arrange
    let current = VaultPath::parse("Lore/Torre.md").expect("valid");
    let inbox = VaultPath::parse("Inbox").expect("valid");
    let locations = [
        NewFileLocation::Root,
        NewFileLocation::CurrentFolder,
        NewFileLocation::Folder(inbox.clone()),
    ];

    // Act
    let folders: Vec<_> = locations
        .iter()
        .map(|location| location.folder_for(Some(&current)))
        .collect();
    let without_note = NewFileLocation::CurrentFolder.folder_for(None);

    // Assert
    assert_eq!(
        folders,
        vec![
            None,
            Some(VaultPath::parse("Lore").expect("valid")),
            Some(inbox)
        ]
    );
    assert_eq!(without_note, None);
}

#[test]
fn writes_the_settings_with_obsidian_keys() {
    // Arrange
    let files = FilesAndLinks::new(
        NewFileLocation::Folder(VaultPath::parse("Inbox").expect("valid")),
        LinkFormat::Absolute,
        true,
        "Recursos".to_string(),
        vec!["Archive/".to_string()],
        TrashOption::None,
    );

    // Act
    let settings = files.to_settings();

    // Assert
    assert_eq!(
        settings,
        vec![
            ("newFileLocation", Data::Text("folder".to_string())),
            ("newFileFolderPath", Data::Text("Inbox".to_string())),
            ("newLinkFormat", Data::Text("absolute".to_string())),
            ("useMarkdownLinks", Data::Boolean(true)),
            ("attachmentFolderPath", Data::Text("Recursos".to_string())),
            (
                "userIgnoreFilters",
                Data::List(vec![Data::Text("Archive/".to_string())])
            ),
            ("trashOption", Data::Text("none".to_string())),
        ]
    );
}

#[test]
fn parses_option_keys() {
    // Arrange
    let formats = ["shortest", "relative", "absolute", "other"];
    let trash = ["system", "local", "none", "other"];

    // Act
    let formats: Vec<_> = formats
        .iter()
        .map(|key| LinkFormat::from_key(key))
        .collect();
    let trash: Vec<_> = trash.iter().map(|key| TrashOption::from_key(key)).collect();

    // Assert
    assert_eq!(
        formats,
        vec![
            Some(LinkFormat::Shortest),
            Some(LinkFormat::Relative),
            Some(LinkFormat::Absolute),
            None
        ]
    );
    assert_eq!(
        trash,
        vec![
            Some(TrashOption::System),
            Some(TrashOption::Local),
            Some(TrashOption::None),
            None
        ]
    );
}

fn text(key: &str, value: &str) -> (String, Data) {
    (key.to_string(), Data::Text(value.to_string()))
}
