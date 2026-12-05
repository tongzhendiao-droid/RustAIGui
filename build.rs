//! Generate the structural contract from the same Rust/serde declarations as the parser.
use serde_json::{Map, Value, json};
use std::{collections::BTreeMap, env, fs, path::PathBuf};
use syn::{Fields, GenericArgument, Item, PathArguments, Type};

fn snake(name: &str) -> String {
    name.chars()
        .enumerate()
        .fold(String::new(), |mut out, (i, c)| {
            if c.is_uppercase() && i > 0 {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
            out
        })
}
fn field_type(ty: &Type) -> (&str, Option<&Type>) {
    let Type::Path(path) = ty else {
        panic!("unsupported contract type");
    };
    let segment = path.path.segments.last().expect("type segment");
    let inner = match &segment.arguments {
        PathArguments::AngleBracketed(args) => args.args.iter().find_map(|arg| match arg {
            GenericArgument::Type(ty) => Some(ty),
            _ => None,
        }),
        _ => None,
    };
    // Return a borrowed spelling from the token is impossible; map supported names explicitly.
    let name = segment.ident.to_string();
    let name = match name.as_str() {
        "String" => "String",
        "bool" => "bool",
        "u16" => "u16",
        "u32" => "u32",
        "i32" => "i32",
        "Vec" => "Vec",
        "Option" => "Option",
        "Node" => "Node",
        "Style" => "Style",
        "Role" => "Role",
        "Variant" => "Variant",
        "Width" => "Width",
        "Align" => "Align",
        "Surface" => "Surface",
        "Elevation" => "Elevation",
        _ => panic!("new schema type {name}: extend contract generator explicitly"),
    };
    (name, inner)
}
fn schema(ty: &Type) -> Value {
    let (name, inner) = field_type(ty);
    match name {
        "String" => json!({"type":"string"}),
        "bool" => json!({"type":"boolean"}),
        "u16" => json!({"type":"integer","minimum":0,"maximum":65535}),
        "u32" => json!({"type":"integer","minimum":0,"maximum":4294967295u64}),
        "i32" => json!({"type":"integer","minimum":-2147483648i64,"maximum":2147483647}),
        "Vec" => json!({"type":"array","items":schema(inner.expect("Vec type"))}),
        "Option" => {
            json!({"anyOf":[schema(inner.expect("Option type")),{"type":"null"}],"default":null})
        }
        other => json!({"$ref":format!("#/$defs/{other}")}),
    }
}
fn fields(fields: &Fields, all_default: bool) -> Value {
    let mut properties = Map::new();
    let mut required = Vec::new();
    for field in fields {
        let name = field.ident.as_ref().expect("named field").to_string();
        let mut default = all_default;
        for attr in &field.attrs {
            if attr.path().is_ident("serde") {
                attr.parse_nested_meta(|meta| {
                    if meta.path.is_ident("default") {
                        default = true;
                        Ok(())
                    } else {
                        Err(meta
                            .error("unsupported serde field attribute: update contract generator"))
                    }
                })
                .expect("supported serde field attributes");
            }
        }
        let (ty, _) = field_type(&field.ty);
        let mut property = schema(&field.ty);
        if default {
            match ty {
                "String" => property["default"] = json!(""),
                "bool" => property["default"] = json!(false),
                _ => {}
            }
        } else if ty != "Option" {
            required.push(name.clone());
        }
        properties.insert(name, property);
    }
    json!({"type":"object","properties":properties,"required":required,"additionalProperties":false})
}
fn main() {
    println!("cargo:rerun-if-changed=src/schema.rs");
    let source = fs::read_to_string("src/schema.rs").expect("read schema declarations");
    let syntax = syn::parse_file(&source).expect("parse schema declarations");
    let mut definitions = BTreeMap::<String, Value>::new();
    let mut kinds = Vec::new();
    let mut document_schema = None;
    for item in syntax.items {
        match item {
            Item::Struct(item) if item.ident == "Document" => {
                document_schema = Some(fields(&item.fields, false));
            }
            Item::Struct(item) if item.ident == "Node" => {
                let names: Vec<_> = item
                    .fields
                    .iter()
                    .map(|f| f.ident.as_ref().unwrap().to_string())
                    .collect();
                assert_eq!(
                    names,
                    ["id", "style", "kind"],
                    "Node shape changed: update flattened contract generation"
                );
            }
            Item::Struct(item) if item.ident == "Style" => {
                definitions.insert("Style".into(), fields(&item.fields, true));
            }
            Item::Enum(item) => {
                let name = item.ident.to_string();
                for attr in &item.attrs {
                    if attr.path().is_ident("serde") {
                        attr.parse_nested_meta(|meta| {
                            let value: syn::LitStr = meta.value()?.parse()?;
                            assert!(
                                (meta.path.is_ident("tag")
                                    && name == "Kind"
                                    && value.value() == "type")
                                    || (meta.path.is_ident("rename_all")
                                        && value.value() == "snake_case"),
                                "serde enum representation changed: update contract generator"
                            );
                            Ok(())
                        })
                        .expect("supported enum representation");
                    }
                }
                let mut variants = Vec::new();
                for variant in item.variants {
                    assert!(
                        !variant
                            .attrs
                            .iter()
                            .any(|attr| attr.path().is_ident("serde")),
                        "variant serde overrides require contract generator support"
                    );
                    let tag = snake(&variant.ident.to_string());
                    if name == "Kind" {
                        let mut node = fields(&variant.fields, false);
                        node["properties"]["id"] = json!({"type":"string","minLength":1});
                        node["properties"]["type"] = json!({"const":tag});
                        node["properties"]["style"] = json!({"$ref":"#/$defs/Style"});
                        node["required"]
                            .as_array_mut()
                            .unwrap()
                            .extend([json!("id"), json!("type")]);
                        kinds.push(tag);
                        variants.push(node);
                    } else {
                        variants.push(match variant.fields {
                            Fields::Unit => json!({"const":tag}),
                            Fields::Unnamed(ref fields) if fields.unnamed.len() == 1 => json!({"type":"object","properties":{tag.clone():schema(&fields.unnamed[0].ty)},"required":[tag],"additionalProperties":false}),
                            _ => panic!("unsupported enum contract shape"),
                        });
                    }
                }
                definitions.insert(
                    if name == "Kind" { "Node".into() } else { name },
                    json!({"oneOf":variants}),
                );
            }
            _ => {}
        }
    }
    let mut contract = document_schema.expect("Document declaration");
    contract["$schema"] = json!("https://json-schema.org/draft/2020-12/schema");
    contract["title"] = json!("Luma document structural contract");
    contract["properties"]["version"]["const"] = json!(1);
    contract["$defs"] = json!(definitions);
    contract["x-component-kinds"] = json!(kinds);
    contract["x-authoritative-validator"] =
        json!("Document::parse, followed by host action/binding/resource validation");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    fs::write(
        out.join("component-contract.json"),
        serde_json::to_vec(&contract).unwrap(),
    )
    .expect("write contract");
}
