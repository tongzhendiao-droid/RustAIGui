//! Edit a document through the public API; print JSON without opening a window or writing files.
use luma_native::{Bindings, Document, Kind};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut document = Document::parse(
        r#"{
          "version": 1,
          "title": "按 ID 编辑",
          "root": {"id":"page","type":"column","children":[
            {"id":"page.heading","type":"text","value":"原始标题","style":{"role":"heading"}},
            {"id":"page.save","type":"button","label":"保存","action":"document.save"}
          ]}
        }"#,
    )?;
    let state = Bindings::default();
    let mut replacement = document
        .find_node("page.heading")
        .ok_or("未找到标题节点")?
        .clone();
    replacement.kind = Kind::Text {
        value: "通过公开接口更新的中文标题".into(),
    };
    document.replace_node("page.heading", replacement, ["document.save"], &state)?;
    println!("{}", serde_json::to_string_pretty(&document)?);
    Ok(())
}
