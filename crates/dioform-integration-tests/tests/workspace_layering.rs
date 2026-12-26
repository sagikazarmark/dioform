//! Check repository manifests here so published adapter tests need no sibling checkouts.

use std::{fs, path::PathBuf};

#[test]
fn workspace_crates_keep_architecture_layers() {
    // dioxus-field's own independence guard lives in its repository now that the crate is
    // consumed from crates.io; this workspace asserts only its own layers.
    let core = manifest("dioform-core");
    assert_has_no_dependencies(
        "dioform-core",
        &core,
        &[
            "dioxus-core",
            "dioform",
            "dioform-derive",
            "dioxus-fullstack",
            "dioxus-server",
            "garde",
            "validator",
        ],
    );

    let facade = manifest("dioform");
    assert_has_dependencies(
        "dioform",
        &facade,
        &[
            "dioxus-core",
            "dioxus-field",
            "dioxus-hooks",
            "dioform-core",
            "dioform-derive",
        ],
    );
    assert_has_no_dependencies(
        "dioform",
        &facade,
        &["dioxus-fullstack", "dioxus-server", "garde", "validator"],
    );

    let derive = manifest("dioform-derive");
    assert_has_no_dependencies(
        "dioform-derive",
        &derive,
        &[
            "dioxus-core",
            "dioform",
            "dioform-core",
            "dioxus-fullstack",
            "dioxus-server",
            "garde",
        ],
    );

    for (adapter, library, other) in [
        ("dioform-garde", "garde", "validator"),
        ("dioform-validator", "validator", "garde"),
    ] {
        let contents = manifest(adapter);
        assert_has_dependencies(
            adapter,
            &contents,
            &["dioform-core", "dioform-validation-adapter", library],
        );
        assert_has_no_dependencies(
            adapter,
            &contents,
            &[
                "dioxus-core",
                "dioform",
                "dioform-derive",
                "dioxus-fullstack",
                "dioxus-server",
                other,
            ],
        );
    }

    let validation_adapter = manifest("dioform-validation-adapter");
    assert_has_dependencies(
        "dioform-validation-adapter",
        &validation_adapter,
        &["dioform-core"],
    );
    assert_has_no_dependencies(
        "dioform-validation-adapter",
        &validation_adapter,
        &[
            "dioxus-core",
            "dioform",
            "dioform-derive",
            "dioxus-fullstack",
            "dioxus-server",
            "garde",
            "validator",
        ],
    );

    let fullstack = manifest("dioform-fullstack");
    assert_has_dependencies(
        "dioform-fullstack",
        &fullstack,
        &[
            "dioxus-core",
            "dioform",
            "dioxus-fullstack",
            "dioxus-server",
        ],
    );
    assert_has_no_dependencies(
        "dioform-fullstack",
        &fullstack,
        &["dioform-core", "dioform-derive", "garde"],
    );
}

#[test]
fn applications_choose_validation_library_features() {
    let workspace = include_str!("../../../Cargo.toml");
    for library in ["garde", "validator"] {
        let adapter = manifest(&format!("dioform-{library}"));
        let requirement = dependency_line(&adapter, library).unwrap();
        let baseline = if requirement.contains("workspace = true") {
            dependency_line(workspace, library).unwrap()
        } else {
            requirement
        };
        assert!(
            baseline.contains("default-features = false"),
            "{library} defaults should be disabled"
        );
        for line in [requirement, baseline] {
            assert!(
                !line.contains("\"derive\"") && !line.contains("\"full\""),
                "only dev-dependencies may enable derive or full: {line}"
            );
        }
    }
}

fn manifest(crate_name: &str) -> String {
    fs::read_to_string(
        workspace_root()
            .join("crates")
            .join(crate_name)
            .join("Cargo.toml"),
    )
    .expect("crate manifest should be readable")
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|path| path.parent())
        .expect("dioform crate should live under crates/")
        .to_path_buf()
}

fn assert_has_dependencies(crate_name: &str, manifest: &str, dependencies: &[&str]) {
    for dependency in dependencies {
        assert!(
            dependency_line(manifest, dependency).is_some(),
            "{crate_name} should depend on {dependency}"
        );
    }
}

fn assert_has_no_dependencies(crate_name: &str, manifest: &str, dependencies: &[&str]) {
    for dependency in dependencies {
        assert!(
            dependency_line(manifest, dependency).is_none(),
            "{crate_name} should not depend on {dependency}"
        );
    }
}

fn dependency_line<'a>(manifest: &'a str, dependency: &str) -> Option<&'a str> {
    let dependency_prefix = format!("{dependency} =");
    let mut is_dev_dependency = false;

    // Executable documentation may use another layer without adding it to the
    // published library's dependency graph. Keep checking normal/build dependencies.
    manifest.lines().map(str::trim_start).find(|&line| {
        if line.starts_with('[') {
            is_dev_dependency = line == "[dev-dependencies]"
                || line.contains(".dev-dependencies]")
                || line.contains(".dev-dependencies.")
                || line.starts_with("[dev-dependencies.");
        }

        !is_dev_dependency && line.starts_with(&dependency_prefix)
    })
}
