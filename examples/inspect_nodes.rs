//! Export structural metadata without exporting user content.
use luma_native::{Bindings, Document};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let document = Document::parse(include_str!("../ui/showcase.json"))?;
    println!(
        "{}",
        serde_json::to_string_pretty(&document.inspect_nodes(&Bindings::default())?)?
    );
    Ok(())
}
