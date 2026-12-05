use luma_native::{Document, Palette, iced, render};

#[test]
fn catalogue_renders_with_both_palettes() {
    let document = Document::parse(include_str!("../ui/components.json")).unwrap();
    document
        .validate_actions(["create", "details", "learn", "delete", "disabled"])
        .unwrap();
    for palette in [Palette::default(), Palette::light()] {
        let _: iced::Element<'_, String> = render(&document.root, palette, |action| action);
    }
}

#[test]
fn documented_json_remains_valid() {
    let guide = include_str!("../docs/ai-guide.md");
    let json = guide
        .split("```json\n")
        .nth(1)
        .unwrap()
        .split("```")
        .next()
        .unwrap();
    let document = Document::parse(json).unwrap();
    document.validate_actions(["project.save"]).unwrap();
}

#[test]
fn existing_documents_remain_compatible() {
    let document = Document::parse(include_str!("../ui/showcase.json")).unwrap();
    document.validate_actions(["increment", "reset"]).unwrap();
    let _: iced::Element<'_, String> = render(&document.root, Palette::default(), |action| action);
}
