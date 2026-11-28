//! Common planning must remain reusable without a target backend or browser host.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

fn target_dependency(name: &str) -> bool {
    name.starts_with("linguini-codegen-") || matches!(name, "js-sys" | "web-sys" | "wasm-bindgen")
}

fn target_path(packages: &[serde_json::Value], root: &str) -> Option<Vec<String>> {
    let packages = packages
        .iter()
        .map(|package| (package["name"].as_str().unwrap(), package))
        .collect::<BTreeMap<_, _>>();
    assert!(packages.contains_key(root), "missing model crate {root}");
    let mut visited = BTreeSet::new();
    let mut pending = vec![(root.to_owned(), vec![root.to_owned()])];
    while let Some((name, path)) = pending.pop() {
        if target_dependency(&name) {
            return Some(path);
        }
        if !visited.insert(name.clone()) {
            continue;
        }
        let Some(package) = packages.get(name.as_str()) else {
            continue;
        };
        for dependency in package["dependencies"].as_array().unwrap() {
            if dependency["kind"] == "dev" {
                continue;
            }
            let name = dependency["name"].as_str().unwrap();
            let mut path = path.clone();
            path.push(name.to_owned());
            pending.push((name.to_owned(), path));
        }
    }
    None
}

#[test]
fn common_model_workspace_graph_excludes_backend_and_browser_dependencies() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .args([
            "metadata",
            "--offline",
            "--locked",
            "--no-deps",
            "--format-version",
            "1",
        ])
        .current_dir(root)
        .output()
        .expect("read workspace dependency metadata");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    for model in [
        "linguini-core",
        "linguini-cldr",
        "linguini-syntax",
        "linguini-ir",
        "linguini-codegen",
    ] {
        assert_eq!(
            target_path(metadata["packages"].as_array().unwrap(), model),
            None,
            "target dependency leaked into {model}"
        );
    }

    // Package names survive Cargo dependency renaming; all platform/build edges matter.
    let mut graph = vec![
        serde_json::json!({"name":"model","dependencies":[{"name":"shared","kind":null}]}),
        serde_json::json!({"name":"shared","dependencies":[]}),
    ];
    for dependency in [
        serde_json::json!({"name":"linguini-codegen-rust","rename":"backend","kind":null}),
        serde_json::json!({"name":"linguini-codegen-vite","kind":"build"}),
        serde_json::json!({"name":"web-sys","kind":null,"target":"cfg(target_arch = \"wasm32\")"}),
    ] {
        graph[1]["dependencies"] = serde_json::json!([dependency]);
        let path = target_path(&graph, "model").expect("transitive target edge must be rejected");
        assert_eq!(&path[..2], ["model", "shared"]);
    }
    graph[1]["dependencies"] =
        serde_json::json!([{"name":"linguini-codegen-ecmascript","kind":"dev"}]);
    assert_eq!(
        target_path(&graph, "model"),
        None,
        "development tests do not become production coupling"
    );
}
