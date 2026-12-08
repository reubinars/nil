//! Every test harness comes from `common::harness`, which turns off the mouse arrow
//! egui_kittest otherwise paints into each rendered frame (and so into snapshots).

use std::path::Path;

/// Each `.rs` file under `dir`, with its path.
fn sources(dir: &Path, out: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).unwrap();
            out.push((path.display().to_string(), text));
        }
    }
}

#[test]
fn every_harness_is_built_by_the_shared_helper() {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut files = Vec::new();
    sources(&tests, &mut files);
    let direct: Vec<String> = files
        .iter()
        .flat_map(|(path, text)| {
            text.lines()
                .enumerate()
                .filter(|(_, line)| {
                    !line.trim_start().starts_with("//")
                        && [
                            concat!("Harness::", "builder("),
                            concat!("Harness::", "new"),
                        ]
                        .iter()
                        .any(|call| line.contains(call))
                })
                .map(move |(n, line)| format!("{path}:{}: {}", n + 1, line.trim()))
        })
        .filter(|hit| !hit.contains("HARNESS_HELPER"))
        .collect();
    assert!(
        direct.is_empty(),
        "build harnesses with common::harness(), not directly:\n{}",
        direct.join("\n")
    );
}
