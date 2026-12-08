//! Guards that read the model's sources from disk: the model stays free of the UI
//! toolkit and of widget state, and the shell reads only the listed model fields.

use std::path::Path;

use crate::state::size_class::EXPANDED_FROM;

/// The model's files, read from disk so a new model file is guarded without
/// being listed: `model.rs` and every file under `model/`, tests included, except
/// these guards, which name what they forbid.
fn model_sources() -> Vec<(String, String)> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![src.join("model.rs")];
    for entry in std::fs::read_dir(src.join("model")).expect("model folder") {
        let path = entry.expect("model file").path();
        if path.extension().is_some_and(|e| e == "rs") && !path.ends_with("guards.rs") {
            files.push(path);
        }
    }
    files
        .into_iter()
        .map(|path| {
            let source = std::fs::read_to_string(&path).expect("model source");
            let name = path
                .strip_prefix(&src)
                .expect("under src")
                .display()
                .to_string();
            (name, source)
        })
        .collect()
}

#[test]
fn the_guards_read_every_model_file() {
    let names: Vec<String> = model_sources().into_iter().map(|(n, _)| n).collect();
    for file in [
        "model.rs",
        "model/keys.rs",
        "model/frame.rs",
        "model/tests.rs",
        "model/test_support.rs",
    ] {
        assert!(
            names.iter().any(|n| n.replace('\\', "/") == file),
            "{file} missing"
        );
    }
    assert!(!names.iter().any(|n| n.ends_with("guards.rs")));
}

#[test]
fn the_model_has_no_ui_toolkit_dependency() {
    for (file, source) in model_sources() {
        for word in ["egui", "eframe"] {
            assert!(!source.contains(word), "{file} names {word}");
        }
    }
}

/// What the model may use from the views besides their Data, Action and Event
/// types: plain types and functions the views hand it. The view modules use egui,
/// so the compiler cannot keep widget state out of the model; this list does.
const VIEW_INTERFACE: [&str; 15] = [
    "InfoRow",
    "MenuPlace",
    "MenuSpec",
    "MenuTarget",
    "OutputPath",
    "PageRows",
    "PanelLayout",
    "PlaylistTile",
    "PromptLayout",
    "RowAlbum",
    "RowSelect",
    "ToastLine",
    "TrackRow",
    "TracksBlock",
    "UpNextGroups",
];

#[test]
fn the_model_uses_only_the_views_interface() {
    for (file, source) in model_sources() {
        for name in view_names(&source) {
            let interface = ["Data", "Action", "Event"]
                .iter()
                .any(|end| name.ends_with(end))
                || VIEW_INTERFACE.contains(&name.as_str());
            assert!(
                interface,
                "{file} uses {name} from the views; widget state belongs in the shell"
            );
        }
    }
}

#[test]
fn the_views_guard_sees_names_imported_and_used_through_a_module() {
    let source = "use crate::views::name_dialog::{self, DialogEvent};\n\
                  use crate::views::playlists::PlaylistData;\n\
                  fn f() { name_dialog::NameDialog::new(); }";
    assert_eq!(
        view_names(source),
        ["DialogEvent", "PlaylistData", "NameDialog"]
    );
}

/// The names `source` takes from `crate::views`: those its `views::` paths import,
/// and those it reaches through a view module it imports as `self`.
fn view_names(source: &str) -> Vec<String> {
    let ident = |s: &str| -> String {
        s.chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect()
    };
    let mut names = Vec::new();
    let mut modules = Vec::new();
    for (at, _) in source.match_indices("views::") {
        let rest = &source[at + "views::".len()..];
        let module = ident(rest);
        assert!(
            !module.is_empty(),
            "import each view module on its own line, so the guard can read it"
        );
        let Some(after) = rest[module.len()..].strip_prefix("::") else {
            continue;
        };
        let imported: Vec<String> = match after.strip_prefix('{') {
            Some(group) => group[..group.find('}').unwrap_or(group.len())]
                .split(',')
                .map(|n| ident(n.trim()))
                .filter(|n| !n.is_empty())
                .collect(),
            None => vec![ident(after)],
        };
        for name in imported {
            if name == "self" {
                modules.push(module.clone());
            } else {
                names.push(name);
            }
        }
    }
    for module in modules {
        let path = format!("{module}::");
        for (at, _) in source.match_indices(&path) {
            let before = &source[..at];
            if before.ends_with("views::") {
                continue;
            }
            names.push(ident(&source[at + path.len()..]));
        }
    }
    names
}

#[test]
fn no_view_names_the_library_or_the_folder_picker() {
    let views = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/views");
    for entry in std::fs::read_dir(views).expect("views folder") {
        let path = entry.expect("view file").path();
        let source = std::fs::read_to_string(&path).expect("view source");
        for name in ["LibrarySource", "pick_folder"] {
            assert!(
                !source.contains(name),
                "{} names {name}; views return actions and the model calls it",
                path.display()
            );
        }
    }
}

#[test]
fn the_models_fields_are_private() {
    let (_, source) = model_sources()
        .into_iter()
        .find(|(file, _)| file.ends_with("model.rs"))
        .expect("model.rs is read");
    let start = source.find("pub struct Model {").expect("Model is defined");
    let end = start + source[start..].find("\n}\n").expect("Model ends");
    for line in source[start..end].lines().skip(1) {
        assert!(
            !line.trim_start().starts_with("pub"),
            "Model field is visible outside the model: {line}; give the shell Data or a method"
        );
    }
}

#[test]
fn no_view_compares_a_width_against_the_size_class_boundary() {
    let views = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/views");
    for entry in std::fs::read_dir(views).expect("views folder") {
        let path = entry.expect("view file").path();
        let source = std::fs::read_to_string(&path).expect("view source");
        assert!(
            !names_the_size_class_boundary(&source),
            "{} names the size class boundary; read `size_class` from its Data",
            path.display()
        );
    }
}

#[test]
fn the_size_class_guard_sees_the_boundary_either_side() {
    assert!(names_the_size_class_boundary("if width >= 1008.0 {"));
    assert!(names_the_size_class_boundary("if w < 1008. {"));
    assert!(names_the_size_class_boundary("if w > 1007.0 {"));
    assert!(names_the_size_class_boundary("const WIDE: f32 = 1_008.0;"));
    assert!(!names_the_size_class_boundary("const LONG: f32 = 21008.0;"));
    assert!(!names_the_size_class_boundary("const W: f32 = 100.8;"));
}

/// Whether `source` holds a number literal whose whole part is either side of the size
/// class boundary: [`EXPANDED_FROM`] or the width just under it.
fn names_the_size_class_boundary(source: &str) -> bool {
    let mut literal = String::new();
    let mut after_word = false;
    for c in source.chars().chain([' ']) {
        if c.is_ascii_digit() || (!literal.is_empty() && (c == '_' || c == '.')) {
            if !after_word {
                literal.push(c);
            }
            continue;
        }
        let whole: String = literal
            .split('.')
            .next()
            .unwrap_or_default()
            .replace('_', "");
        let boundary = EXPANDED_FROM as u32;
        if whole == (boundary - 1).to_string() || whole == boundary.to_string() {
            return true;
        }
        literal.clear();
        after_word = c.is_alphanumeric() || c == '_';
    }
    false
}
