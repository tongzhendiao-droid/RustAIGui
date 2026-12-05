//! AI-oriented declarative interfaces rendered with iced.
//!
//! Documents describe structure and appearance; the host owns business actions.
//! ```
//! use luma_native::{Document, Actions};
//! let document = Document::parse(r#"{
//!   "version":1,"title":"App",
//!   "root":{"id":"save","type":"button","label":"Save","action":"save"}
//! }"#)?;
//! let mut actions = Actions::<bool>::new();
//! actions.register("save", |saved| *saved = true)?;
//! actions.validate(&document)?;
//! let mut saved = false;
//! actions.dispatch("save", &mut saved)?;
//! assert!(saved);
//! # Ok::<(), String>(())
//! ```

mod actions;
mod assets;
mod contract;
mod data_view;
mod editing;
mod inspection;
mod reload;
mod renderer;
mod runtime;
pub mod schema;
mod state;

pub use actions::Actions;
pub use assets::Assets;
pub use contract::{ParseDiagnostic, component_contract};
pub use data_view::{DataColumn, DataEvent, DataRow, DataView};
pub use iced;
pub use inspection::NodeInfo;
pub use reload::{ReloadError, ReloadFile, ReloadStatus};
pub use renderer::{Palette, render, render_bound, render_experience};
pub use runtime::{ExperienceEvent, Runtime};
pub use schema::{Align, Document, Elevation, Kind, Node, Role, Style, Surface, Variant, Width};
pub use state::{Bindings, UiEvent, Value};
