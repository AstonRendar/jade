use jade_notes::domain::service::LinkWriter;
use jade_notes::domain::value_object::{LinkFormat, VaultPath};

#[test]
fn writes_the_shortest_wikilink_that_resolves() {
    // Arrange
    let writer = writer(LinkFormat::Shortest, false);

    // Act
    let links = [
        writer.write(&path("Diario/Hoy.md"), &path("Viajes/Roma.md"), None, false),
        writer.write(&path("Diario/Hoy.md"), &path("Viajes/Plan.md"), None, false),
        writer.write(&path("Diario/Hoy.md"), &path("Fotos/mapa.png"), None, true),
    ];

    // Assert
    assert_eq!(links, ["[[Roma]]", "[[Viajes/Plan]]", "![[mapa.png]]"]);
}

#[test]
fn writes_relative_and_absolute_paths() {
    // Arrange
    let relative = writer(LinkFormat::Relative, false);
    let absolute = writer(LinkFormat::Absolute, false);

    // Act
    let links = [
        relative.write(&path("Diario/Hoy.md"), &path("Viajes/Roma.md"), None, false),
        relative.write(
            &path("Viajes/Plan.md"),
            &path("Viajes/Roma.md"),
            None,
            false,
        ),
        absolute.write(&path("Diario/Hoy.md"), &path("Viajes/Roma.md"), None, false),
    ];

    // Assert
    assert_eq!(links, ["[[../Viajes/Roma]]", "[[Roma]]", "[[Viajes/Roma]]"]);
}

#[test]
fn adds_the_text_as_an_alias_when_it_differs() {
    // Arrange
    let writer = writer(LinkFormat::Shortest, false);

    // Act
    let links = [
        writer.write(
            &path("Hoy.md"),
            &path("Viajes/Roma.md"),
            Some("Roma"),
            false,
        ),
        writer.write(
            &path("Hoy.md"),
            &path("Viajes/Roma.md"),
            Some("roma"),
            false,
        ),
    ];

    // Assert
    assert_eq!(links, ["[[Roma]]", "[[Roma|roma]]"]);
}

#[test]
fn writes_markdown_links_percent_encoded_with_the_extension() {
    // Arrange
    let writer = writer(LinkFormat::Shortest, true);

    // Act
    let links = [
        writer.write(&path("Hoy.md"), &path("Viajes/Plan.md"), None, false),
        writer.write(
            &path("Hoy.md"),
            &path("Viajes/Roma.md"),
            Some("la ciudad"),
            false,
        ),
        writer.write(&path("Hoy.md"), &path("Fotos/mapa.png"), None, true),
    ];

    // Assert
    assert_eq!(
        links,
        [
            "[Plan](Viajes/Plan.md)",
            "[la ciudad](Roma.md)",
            "![](mapa.png)",
        ]
    );
}

fn writer(format: LinkFormat, markdown: bool) -> LinkWriter {
    let files: Vec<VaultPath> = [
        "Viajes/Roma.md",
        "Viajes/Plan.md",
        "Archivo/Plan.md",
        "Diario/Hoy.md",
        "Hoy.md",
        "Fotos/mapa.png",
    ]
    .iter()
    .map(|file| path(file))
    .collect();
    LinkWriter::new(format, markdown, &files)
}

fn path(raw: &str) -> VaultPath {
    VaultPath::parse(raw).expect("valid path")
}
