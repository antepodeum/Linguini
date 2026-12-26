use assert_cmd::Command;
use predicates::prelude::PredicateBooleanExt;
use predicates::str::contains;
use serde_json::Value;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn linguini() -> Command {
    assert_cmd::cargo::cargo_bin_cmd!("linguini")
}

#[test]
fn help_is_generated_by_cli_argument_parser() {
    let snapshot = include_str!("../../../tests/fixtures/golden/snapshots/cli-help.txt");

    linguini()
        .arg("--help")
        .assert()
        .success()
        .stdout(snapshot)
        .stderr("");
}

#[test]
fn no_public_cldr_subcommand_exists() {
    linguini()
        .args(["cldr", "status"])
        .assert()
        .failure()
        .stderr(contains("cldr"));
}

#[test]
fn init_command_creates_project_files_without_cache_config() {
    let project = TempDir::new().expect("temp project");

    linguini()
        .current_dir(project.path())
        .arg("init")
        .assert()
        .success()
        .stdout(contains("created linguini.toml"))
        .stdout(contains("created schema"))
        .stdout(contains("created locales"));

    let config = fs::read_to_string(project.path().join("linguini.toml")).expect("config");
    assert!(project.path().join("linguini.toml").exists());
    assert!(project.path().join("schema").is_dir());
    assert!(project.path().join("locales").is_dir());
    assert!(!config.contains("cache"));
    assert!(!config.contains("[web]"));
    assert!(!config.contains("framework ="));
    assert!(config.contains("[targets.ts]"));
    assert!(config.contains("out = \"src/generated/linguini\""));
    assert!(config.contains("gitignore = true"));
}

#[test]
fn check_command_lists_schema_and_locale_files() {
    let project = TempDir::new().expect("temp project");
    linguini()
        .current_dir(project.path())
        .arg("init")
        .assert()
        .success();

    let schema_dir = project.path().join("schema/shop");
    let locale_dir = project.path().join("locales/shop/delivery");
    fs::create_dir_all(&schema_dir).expect("schema dir");
    fs::create_dir_all(&locale_dir).expect("locale dir");
    fs::write(schema_dir.join("delivery.lgs"), "delivery\n").expect("schema file");
    fs::write(locale_dir.join("en.lgl"), "delivery = Delivered\n").expect("locale file");

    linguini()
        .current_dir(project.path())
        .arg("check")
        .assert()
        .success()
        .stdout(contains("schema files:"))
        .stdout(contains("schema/shop/delivery.lgs [shop.delivery]"))
        .stdout(contains("locale files:"))
        .stdout(contains("locales/shop/delivery/en.lgl [en:shop.delivery]"));
}

#[test]
fn check_command_reports_syntax_diagnostics_on_stderr() {
    let project = TempDir::new().expect("temp project");
    linguini()
        .current_dir(project.path())
        .arg("init")
        .assert()
        .success();

    let schema_dir = project.path().join("schema/shop");
    fs::create_dir_all(&schema_dir).expect("schema dir");
    fs::write(schema_dir.join("broken.lgs"), "delivery(fruit: Fruit\n").expect("schema file");

    linguini()
        .current_dir(project.path())
        .arg("check")
        .assert()
        .failure()
        .stderr(contains("Error:"))
        .stderr(contains("schema/shop/broken.lgs"))
        .stderr(contains("schema syntax error"));
}

#[test]
fn check_command_reports_missing_messages_for_empty_locale_file() {
    let project = TempDir::new().expect("temp project");
    linguini()
        .current_dir(project.path())
        .arg("init")
        .assert()
        .success();

    let schema_dir = project.path().join("schema/shop");
    let locale_dir = project.path().join("locales/shop/delivery");
    fs::create_dir_all(&schema_dir).expect("schema dir");
    fs::create_dir_all(&locale_dir).expect("locale dir");
    fs::write(schema_dir.join("delivery.lgs"), "delivery\n").expect("schema file");
    fs::write(locale_dir.join("en.lgl"), "").expect("locale file");

    linguini()
        .current_dir(project.path())
        .arg("check")
        .assert()
        .failure()
        .stderr(contains(
            "locale `en` for schema namespace `shop.delivery` is missing 1 schema message: `delivery`",
        ))
        .stderr(contains("locales/shop/delivery/en.lgl"))
        .stderr(contains("Fix: add missing locale message stubs"))
        .stderr(contains("linguini fix missing-messages:shop.delivery:en"))
        .stderr(predicates::str::is_match("locale file contains no declarations").unwrap().not());
}

#[test]
fn check_reports_missing_schema_messages_in_matching_locale_namespace() {
    let project = TempDir::new().expect("temp project");
    linguini()
        .current_dir(project.path())
        .arg("init")
        .assert()
        .success();

    let schema_dir = project.path().join("schema");
    let locale_dir = project.path().join("locales/shop");
    fs::create_dir_all(&schema_dir).expect("schema dir");
    fs::create_dir_all(&locale_dir).expect("locale dir");
    fs::write(schema_dir.join("shop.lgs"), "delivery\ncounted\n").expect("schema file");
    fs::write(locale_dir.join("en.lgl"), "delivery = Delivered\n").expect("locale file");

    linguini()
        .current_dir(project.path())
        .arg("check")
        .assert()
        .failure()
        .stderr(contains(
            "locale `en` for schema namespace `shop` is missing 1 schema message: `counted`",
        ))
        .stderr(contains("locales/shop/en.lgl"));
}

#[test]
fn check_requires_locales_to_follow_schema_namespace_directories() {
    let project = TempDir::new().expect("temp project");
    linguini()
        .current_dir(project.path())
        .arg("init")
        .assert()
        .success();

    let schema_dir = project.path().join("schema");
    let locale_dir = project.path().join("locales");
    fs::create_dir_all(&schema_dir).expect("schema dir");
    fs::create_dir_all(&locale_dir).expect("locale dir");
    fs::write(schema_dir.join("shop.lgs"), "delivery\n").expect("schema file");
    fs::write(locale_dir.join("en.lgl"), "delivery = Delivered\n").expect("locale file");

    linguini()
        .current_dir(project.path())
        .arg("check")
        .assert()
        .failure()
        .stderr(contains(
            "required locale file is missing for schema namespace `shop`: `en`",
        ))
        .stderr(contains("expected path: locales/shop/en.lgl"))
        .stderr(contains(
            "locale namespace `<root>` has no matching schema namespace",
        ));
}

#[test]
fn build_rejects_filesystem_and_group_namespace_collision() {
    let project = TempDir::new().expect("temp project");
    linguini()
        .current_dir(project.path())
        .arg("init")
        .assert()
        .success();

    let nested_schema_dir = project.path().join("schema/shop");
    let outer_locale_dir = project.path().join("locales/shop");
    let nested_locale_dir = outer_locale_dir.join("checkout");
    fs::create_dir_all(&nested_schema_dir).expect("nested schema dir");
    fs::create_dir_all(&nested_locale_dir).expect("nested locale dir");
    fs::write(
        project.path().join("schema/shop.lgs"),
        "checkout { title }\n",
    )
    .expect("outer schema");
    fs::write(nested_schema_dir.join("checkout.lgs"), "title\n").expect("nested schema");
    fs::write(
        outer_locale_dir.join("en.lgl"),
        "checkout { title = Outer }\n",
    )
    .expect("outer locale");
    fs::write(nested_locale_dir.join("en.lgl"), "title = Nested\n").expect("nested locale");

    linguini()
        .current_dir(project.path())
        .arg("build")
        .assert()
        .failure()
        .stderr(contains("duplicate message symbol `shop.checkout.title`"));
}

#[test]
fn check_command_warns_for_secondary_locale_missing_messages() {
    let project = TempDir::new().expect("temp project");
    linguini()
        .current_dir(project.path())
        .arg("init")
        .assert()
        .success();

    fs::write(
        project.path().join("linguini.toml"),
        r#"[project]
name = "shop"
default_locale = "en"
locales = ["en", "ru"]

[paths]
schema = "schema"
locale = "locales"

[targets.ts]
out = "src/generated/linguini"
declaration = true
"#,
    )
    .expect("config");

    let schema_dir = project.path().join("schema");
    let locale_dir = project.path().join("locales/shop");
    fs::create_dir_all(&schema_dir).expect("schema dir");
    fs::create_dir_all(&locale_dir).expect("locale dir");
    fs::write(schema_dir.join("shop.lgs"), "delivery\ncounted\n").expect("schema file");
    fs::write(
        locale_dir.join("en.lgl"),
        "delivery = Delivered\ncounted = Counted\n",
    )
    .expect("default locale file");
    fs::write(locale_dir.join("ru.lgl"), "delivery = Доставлено\n").expect("secondary locale file");

    linguini()
        .current_dir(project.path())
        .arg("check")
        .assert()
        .success()
        .stdout(contains("Warning:"))
        .stdout(contains(
            "locale `ru` for schema namespace `shop` is missing 1 schema message: `counted`",
        ))
        .stdout(contains("Fix: add missing locale message stubs"))
        .stdout(contains("linguini fix missing-messages:shop:ru"));
}

#[test]
fn check_and_build_can_deny_project_warnings() {
    let project = TempDir::new().expect("temp project");
    linguini()
        .current_dir(project.path())
        .arg("init")
        .assert()
        .success();

    fs::write(
        project.path().join("linguini.toml"),
        r#"[project]
name = "shop"
default_locale = "en"
locales = ["en", "ru"]

[paths]
schema = "schema"
locale = "locales"

[targets.ts]
out = "src/generated/linguini"
declaration = true
"#,
    )
    .expect("config");

    let schema_dir = project.path().join("schema");
    let locale_dir = project.path().join("locales/shop");
    fs::create_dir_all(&schema_dir).expect("schema dir");
    fs::create_dir_all(&locale_dir).expect("locale dir");
    fs::write(schema_dir.join("shop.lgs"), "delivery\ncounted\n").expect("schema file");
    fs::write(
        locale_dir.join("en.lgl"),
        "delivery = Delivered\ncounted = Counted\n",
    )
    .expect("default locale file");
    fs::write(locale_dir.join("ru.lgl"), "delivery = Доставлено\n").expect("secondary locale file");

    for command in ["check", "build"] {
        linguini()
            .current_dir(project.path())
            .args([command, "--deny-warnings"])
            .assert()
            .failure()
            .stderr(contains("Warning:"))
            .stderr(contains(
                "locale `ru` for schema namespace `shop` is missing 1 schema message: `counted`",
            ));
    }

    assert!(!project.path().join("src/generated/linguini").exists());
}

#[test]
fn fix_command_applies_missing_locale_and_message_stubs() {
    let project = TempDir::new().expect("temp project");
    linguini()
        .current_dir(project.path())
        .arg("init")
        .assert()
        .success();

    fs::write(
        project.path().join("linguini.toml"),
        r#"[project]
name = "shop"
default_locale = "en"
locales = ["en", "ru"]

[paths]
schema = "schema"
locale = "locales"

[targets.ts]
out = "src/generated/linguini"
declaration = true
"#,
    )
    .expect("config");

    let schema_dir = project.path().join("schema");
    let locale_dir = project.path().join("locales/shop");
    fs::create_dir_all(&schema_dir).expect("schema dir");
    fs::create_dir_all(&locale_dir).expect("locale dir");
    fs::write(schema_dir.join("shop.lgs"), "delivery\ncounted\n").expect("schema file");
    fs::write(locale_dir.join("en.lgl"), "delivery = Delivered\n").expect("locale file");

    linguini()
        .current_dir(project.path())
        .args(["fix", "--all"])
        .assert()
        .success()
        .stdout(contains("applied missing-messages:shop:en"))
        .stdout(contains("applied missing-locale:shop:ru"));

    let en = fs::read_to_string(locale_dir.join("en.lgl")).expect("en locale");
    let ru = fs::read_to_string(locale_dir.join("ru.lgl")).expect("ru locale");
    assert!(en.contains("counted = TODO"));
    assert!(ru.contains("delivery = TODO"));
    assert!(ru.contains("counted = TODO"));
}

#[test]
fn fix_command_applies_fix_type_and_file_scope() {
    let project = TempDir::new().expect("temp project");
    linguini()
        .current_dir(project.path())
        .arg("init")
        .assert()
        .success();

    fs::write(
        project.path().join("linguini.toml"),
        r#"[project]
name = "shop"
default_locale = "en"
locales = ["en", "ru"]

[paths]
schema = "schema"
locale = "locales"

[targets.ts]
out = "src/generated/linguini"
declaration = true
"#,
    )
    .expect("config");

    let schema_dir = project.path().join("schema");
    let locale_dir = project.path().join("locales/shop");
    fs::create_dir_all(&schema_dir).expect("schema dir");
    fs::create_dir_all(&locale_dir).expect("locale dir");
    fs::write(schema_dir.join("shop.lgs"), "delivery\ncounted\n").expect("schema file");
    fs::write(locale_dir.join("en.lgl"), "delivery = Delivered\n").expect("en locale");
    fs::write(locale_dir.join("ru.lgl"), "delivery = Доставлено\n").expect("ru locale");

    linguini()
        .current_dir(project.path())
        .args(["fix", "--file", "locales/shop/ru.lgl", "--all"])
        .assert()
        .success()
        .stdout(contains("applied missing-messages:shop:ru"))
        .stdout(
            predicates::str::is_match("missing-messages:shop:en")
                .unwrap()
                .not(),
        );

    let en = fs::read_to_string(locale_dir.join("en.lgl")).expect("en locale");
    let ru = fs::read_to_string(locale_dir.join("ru.lgl")).expect("ru locale");
    assert!(!en.contains("counted = TODO"));
    assert!(ru.contains("counted = TODO"));

    linguini()
        .current_dir(project.path())
        .args(["fix", "--type", "missing-messages"])
        .assert()
        .success()
        .stdout(contains("applied missing-messages:shop:en"));

    let en = fs::read_to_string(locale_dir.join("en.lgl")).expect("en locale");
    assert!(en.contains("counted = TODO"));
}

#[test]
fn build_command_generates_javascript_preserves_user_files_and_needs_no_cldr_cache() {
    let project = TempDir::new().expect("temp project");
    linguini()
        .current_dir(project.path())
        .arg("init")
        .assert()
        .success();

    let schema_dir = project.path().join("schema/shop");
    let locale_dir = project.path().join("locales/shop/delivery");
    fs::create_dir_all(&schema_dir).expect("schema dir");
    fs::create_dir_all(&locale_dir).expect("locale dir");
    fs::write(schema_dir.join("delivery.lgs"), "delivery(count: Number)\n").expect("schema file");
    fs::write(locale_dir.join("en.lgl"), "delivery = {count} deliveries\n").expect("locale file");

    linguini()
        .current_dir(project.path())
        .arg("build")
        .assert()
        .success()
        .stdout(contains("generated files:"))
        .stdout(contains("src/generated/linguini/locales/en.js"))
        .stdout(contains("build: ok"));

    assert!(project
        .path()
        .join("src/generated/linguini/locales/en.js")
        .exists());
    assert!(project
        .path()
        .join("src/generated/linguini/index.js")
        .exists());
    let generated_gitignore =
        fs::read_to_string(project.path().join("src/generated/linguini/.gitignore"))
            .expect("generated gitignore");
    assert_eq!(
        generated_gitignore,
        "# Generated by Linguini. Do not edit.\n*\n"
    );

    let generated_root = project.path().join("src/generated/linguini");
    assert_codegen_source_maps(&generated_root);
    let ownership = fs::read_to_string(generated_root.join(".linguini-generated-manifest"))
        .expect("ownership manifest");
    for path in [
        "index.js.map",
        "locale.js.map",
        "locales/en.js.map",
        "locales/en/shop.js.map",
    ] {
        assert!(
            ownership.lines().any(|owned| owned == path),
            "owned project map {path}"
        );
    }

    let user_file = project.path().join("src/generated/linguini/user-notes.txt");
    fs::write(&user_file, "keep me\n").expect("user file");
    linguini()
        .current_dir(project.path())
        .arg("build")
        .assert()
        .success();
    assert_eq!(
        fs::read_to_string(user_file).expect("preserved user file"),
        "keep me\n"
    );
    assert!(!project.path().join(".linguini/cache").exists());
}

#[test]
fn generate_command_outputs_rendered_locale_matrix() {
    let project = TempDir::new().expect("temp project");
    linguini()
        .current_dir(project.path())
        .arg("init")
        .assert()
        .success();

    let schema_dir = project.path().join("schema");
    let locale_dir = project.path().join("locales/shop");
    fs::create_dir_all(&schema_dir).expect("schema dir");
    fs::create_dir_all(&locale_dir).expect("locale dir");
    fs::write(
        schema_dir.join("shop.lgs"),
        "enum Fruit {\n  apple\n  pear\n}\ncounted(count: Number, fruit: Fruit)\ntype Instant = Date\nseen(value: Instant)\n",
    )
    .expect("schema file");
    fs::write(
        locale_dir.join("en.lgl"),
        "impl Fruit {\n  apple {\n    form gen(Plural) {\n      one => apple\n      _ => apples\n    }\n  }\n  pear {\n    form gen(Plural) {\n      one => pear\n      _ => pears\n    }\n  }\n}\ncounted = {count} {fruit.gen(count)}\nfn Receipt(value: Instant) { _ => {value @date(skeleton = \"yMMMd\")} / {value @date(skeleton = \"Hms\")} }\nfn Forward(value: Instant) { _ => {Receipt(value)} }\nseen = {Forward(value)}\n",
    )
    .expect("locale file");

    linguini()
        .current_dir(project.path())
        .arg("generate")
        .assert()
        .success()
        .stdout(predicates::str::contains("\u{1b}[").not())
        .stdout(contains("locale"))
        .stdout(contains("en"))
        .stdout(contains("message shop.counted"))
        .stdout(contains("fruit"))
        .stdout(contains("apple"))
        .stdout(contains("pear"))
        .stdout(contains("count"))
        .stdout(contains("5"))
        .stdout(contains("=> 1 apple"))
        .stdout(contains("=> 5 apples"))
        .stdout(contains("message shop.seen"))
        .stdout(contains("value=0\n      => Jan 1, 1970 / 00:00:00"))
        .stdout(contains("value=-1\n      => Dec 31, 1969 / 23:59:59"))
        .stdout(predicates::str::contains("\"locales\"").not());
}

#[test]
fn check_exposes_machine_diagnostic_formats() {
    linguini()
        .args(["check", "--help"])
        .assert()
        .success()
        .stdout(contains("--format <FORMAT>"))
        .stdout(contains("possible values: human, json, sarif"));
}

#[test]
fn check_json_reports_structured_diagnostics_and_fixes() {
    let project = machine_diagnostic_project();
    let assert = linguini()
        .current_dir(project.path())
        .args(["check", "--format", "json"])
        .assert()
        .failure()
        .stderr("");
    let document: Value =
        serde_json::from_slice(&assert.get_output().stdout).expect("valid JSON diagnostics");

    assert_eq!(document["version"], 1);
    assert_eq!(document["tool"]["name"], "linguini");
    assert_eq!(document["success"], false);
    let diagnostics = document["diagnostics"]
        .as_array()
        .expect("diagnostic array");
    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic["code"] == "linguini.syntax"
            && diagnostic["category"] == "syntax"
            && diagnostic["severity"] == "error"
            && diagnostic["path"] == "schema/broken.lgs"
            && diagnostic["range"]["start"]["line"].as_u64().is_some()
    }));
    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic["severity"] == "warning" && diagnostic["path"] == "locales/shop/ru.lgl"
    }));
    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic["related"].as_array().is_some_and(|related| {
            related.iter().any(|location| {
                location["path"] == "locales/shop/en.lgl"
                    && location["range"]["start"]["byteOffset"].as_u64().is_some()
            })
        })
    }));
    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic["fixes"].as_array().is_some_and(|fixes| {
            fixes.iter().any(|fix| {
                fix["kind"] == "replace"
                    && fix["path"].as_str().is_some()
                    && fix["range"]["start"]["line"].as_u64().is_some()
                    && fix["replacement"]
                        .as_str()
                        .is_some_and(|text| !text.is_empty())
            })
        })
    }));
}

#[test]
fn check_sarif_emits_sarif_2_1_results_and_artifact_changes() {
    let project = machine_diagnostic_project();
    let assert = linguini()
        .current_dir(project.path())
        .args(["check", "--format", "sarif"])
        .assert()
        .failure()
        .stderr("");
    let document: Value =
        serde_json::from_slice(&assert.get_output().stdout).expect("valid SARIF JSON");

    assert_eq!(document["version"], "2.1.0");
    assert_eq!(
        document["$schema"],
        "https://docs.oasis-open.org/sarif/sarif/v2.1.0/errata01/os/schemas/sarif-schema-2.1.0.json"
    );
    let run = &document["runs"][0];
    assert_eq!(run["tool"]["driver"]["name"], "Linguini");
    assert_eq!(run["invocations"][0]["executionSuccessful"], false);
    assert!(run["tool"]["driver"]["rules"]
        .as_array()
        .is_some_and(|rules| rules.iter().any(|rule| rule["id"] == "linguini.syntax")));
    let results = run["results"].as_array().expect("SARIF results");
    assert!(results.iter().any(|result| result["level"] == "error"));
    assert!(results.iter().any(|result| result["level"] == "warning"));
    assert!(results.iter().any(|result| {
        result["locations"][0]["physicalLocation"]["artifactLocation"]["uri"] == "schema/broken.lgs"
            && result["locations"][0]["physicalLocation"]["region"]["startLine"]
                .as_u64()
                .is_some()
    }));
    assert!(results.iter().any(|result| {
        result["relatedLocations"]
            .as_array()
            .is_some_and(|locations| !locations.is_empty())
    }));
    assert!(results.iter().any(|result| {
        result["fixes"].as_array().is_some_and(|fixes| {
            fixes.iter().any(|fix| {
                fix["artifactChanges"][0]["artifactLocation"]["uri"]
                    .as_str()
                    .is_some()
                    && fix["artifactChanges"][0]["replacements"][0]["deletedRegion"]["startLine"]
                        .as_u64()
                        .is_some()
                    && fix["artifactChanges"][0]["replacements"][0]["insertedContent"]["text"]
                        .as_str()
                        .is_some_and(|text| !text.is_empty())
            })
        })
    }));
}

#[test]
fn check_matches_documented_resolvable_type_and_branch_scope() {
    let project = TempDir::new().expect("temp project");
    fs::write(
        project.path().join("linguini.toml"),
        r#"[project]
name = "docs-contract"
default_locale = "en"
locales = ["en"]

[paths]
schema = "schema"
locale = "locales"
"#,
    )
    .expect("config");
    fs::create_dir_all(project.path().join("schema")).expect("schema dir");
    fs::create_dir_all(project.path().join("locales/main")).expect("locale dir");
    fs::write(
        project.path().join("schema/main.lgs"),
        "enum Choice { yes, no }\ndelivery(count: Number)\nunused\n",
    )
    .expect("schema");
    fs::write(
        project.path().join("locales/main/en.lgl"),
        "form Label(Choice) {\n  yes => Yes\n}\n\
         fn choose(Plural, value: String) {\n  _ => {value}\n}\n\
         delivery = {choose(count, count)}\n\
         unused = Not referenced by application source\n",
    )
    .expect("locale");

    let assert = linguini()
        .current_dir(project.path())
        .args(["check", "--format", "json"])
        .assert()
        .failure()
        .stderr("");
    let document: Value =
        serde_json::from_slice(&assert.get_output().stdout).expect("valid JSON diagnostics");
    let diagnostics = document["diagnostics"]
        .as_array()
        .expect("diagnostic array");
    let codes = diagnostics
        .iter()
        .filter_map(|diagnostic| diagnostic["code"].as_str())
        .collect::<Vec<_>>();

    assert!(codes.contains(&"linguini.incomplete_match"));
    assert!(codes.contains(&"linguini.type_mismatch"));
    assert!(
        diagnostics.iter().all(|diagnostic| {
            !diagnostic["code"]
                .as_str()
                .is_some_and(|code| code.contains("unused"))
                && !diagnostic["message"]
                    .as_str()
                    .is_some_and(|message| message.contains("unused message"))
        }),
        "application usage is outside analyzer scope: {diagnostics:#?}"
    );
}

#[test]
fn configured_unused_message_analysis_is_project_scoped_and_machine_readable() {
    let project = unused_message_project();
    let assert = linguini()
        .current_dir(project.path())
        .args(["check", "--format", "json"])
        .assert()
        .success()
        .stderr("");
    let document: Value =
        serde_json::from_slice(&assert.get_output().stdout).expect("valid JSON diagnostics");
    let diagnostics = document["diagnostics"]
        .as_array()
        .expect("diagnostic array");
    let unused = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic["code"] == "unused_message")
        .collect::<Vec<_>>();

    assert_eq!(document["success"], true);
    assert_eq!(unused.len(), 2, "{diagnostics:#?}");
    assert!(unused.iter().all(|diagnostic| {
        diagnostic["category"] == "lint"
            && diagnostic["lintName"] == "unused_message"
            && diagnostic["severity"] == "warning"
            && diagnostic["path"] == "schema/main.lgs"
            && diagnostic["range"]["start"]["line"].as_u64().is_some()
    }));
    let messages = unused
        .iter()
        .filter_map(|diagnostic| diagnostic["message"].as_str())
        .collect::<Vec<_>>();
    assert!(messages
        .iter()
        .any(|message| message.contains("main.unused")));
    assert!(messages
        .iter()
        .any(|message| message.contains("main.excluded_only")));
    assert!(messages
        .iter()
        .all(|message| !message.contains("main.ignored")));

    linguini()
        .current_dir(project.path())
        .args(["check", "--deny-warnings"])
        .assert()
        .failure()
        .stderr(contains("schema message `main.unused` is not referenced"));
    linguini()
        .current_dir(project.path())
        .args(["build", "--deny-warnings"])
        .assert()
        .failure()
        .stderr(contains("schema message `main.unused` is not referenced"));
    assert!(!project.path().join("build/generated").exists());
}

#[test]
fn configured_unused_message_analysis_is_emitted_in_sarif() {
    let project = unused_message_project();
    let assert = linguini()
        .current_dir(project.path())
        .args(["check", "--format", "sarif"])
        .assert()
        .success()
        .stderr("");
    let document: Value =
        serde_json::from_slice(&assert.get_output().stdout).expect("valid SARIF diagnostics");
    let run = &document["runs"][0];

    assert!(run["tool"]["driver"]["rules"]
        .as_array()
        .is_some_and(|rules| rules.iter().any(|rule| rule["id"] == "unused_message")));
    assert!(run["results"].as_array().is_some_and(|results| {
        results.iter().any(|result| {
            result["ruleId"] == "unused_message"
                && result["level"] == "warning"
                && result["locations"][0]["physicalLocation"]["artifactLocation"]["uri"]
                    == "schema/main.lgs"
                && result["locations"][0]["physicalLocation"]["region"]["startLine"]
                    .as_u64()
                    .is_some()
        })
    }));
}

#[test]
fn configured_unused_message_analysis_excludes_typescript_output_automatically() {
    let project = unused_message_project();
    let config_path = project.path().join("linguini.toml");
    let config = fs::read_to_string(&config_path)
        .expect("config")
        .replace("out = \"build/generated\"", "out = \"src/generated\"");
    fs::write(&config_path, config).expect("updated config");
    fs::create_dir_all(project.path().join("src/generated")).expect("generated output dir");
    fs::write(
        project.path().join("src/generated/stale.ts"),
        "l.main.unused();\n",
    )
    .expect("stale generated source");

    let assert = linguini()
        .current_dir(project.path())
        .args(["check", "--format", "json"])
        .assert()
        .success()
        .stderr("");
    let document: Value =
        serde_json::from_slice(&assert.get_output().stdout).expect("valid JSON diagnostics");
    let diagnostics = document["diagnostics"]
        .as_array()
        .expect("diagnostic array");

    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic["code"] == "unused_message"
            && diagnostic["message"]
                .as_str()
                .is_some_and(|message| message.contains("main.unused"))
    }));
}

#[test]
fn configured_unused_message_analysis_fails_for_a_missing_source_root() {
    let project = unused_message_project();
    fs::remove_dir_all(project.path().join("src")).expect("remove configured source");

    linguini()
        .current_dir(project.path())
        .arg("check")
        .assert()
        .failure()
        .stderr(contains("src"))
        .stderr(contains("NotFound"));
}

#[test]
fn build_json_keeps_stdout_machine_readable_and_generates_files() {
    let project = TempDir::new().expect("temp project");
    linguini()
        .current_dir(project.path())
        .arg("init")
        .assert()
        .success();
    let schema_dir = project.path().join("schema/shop");
    let locale_dir = project.path().join("locales/shop/delivery");
    fs::create_dir_all(&schema_dir).expect("schema dir");
    fs::create_dir_all(&locale_dir).expect("locale dir");
    fs::write(schema_dir.join("delivery.lgs"), "delivery\n").expect("schema file");
    fs::write(locale_dir.join("en.lgl"), "delivery = Delivered\n").expect("locale file");

    let assert = linguini()
        .current_dir(project.path())
        .args(["build", "--format", "json"])
        .assert()
        .success()
        .stderr("");
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).expect("UTF-8 output");
    let document: Value = serde_json::from_str(&stdout).expect("valid JSON build diagnostics");

    assert_eq!(document["success"], true);
    assert_eq!(document["diagnostics"].as_array().map(Vec::len), Some(0));
    assert!(!stdout.contains("build: ok"));
    assert!(project
        .path()
        .join("src/generated/linguini/index.js")
        .exists());
}

fn unused_message_project() -> TempDir {
    let project = TempDir::new().expect("temp project");
    fs::write(
        project.path().join("linguini.toml"),
        r#"[project]
name = "unused-analysis"
default_locale = "en"
locales = ["en"]

[paths]
schema = "schema"
locale = "locales"

[targets.ts]
out = "build/generated"
declaration = true

[analysis.unused_messages]
sources = ["src"]
exclude = ["src/excluded"]
ignore = ["main.ignored"]
"#,
    )
    .expect("config");
    fs::create_dir_all(project.path().join("schema")).expect("schema dir");
    fs::create_dir_all(project.path().join("locales/main")).expect("locale dir");
    fs::create_dir_all(project.path().join("src/routes")).expect("application dir");
    fs::create_dir_all(project.path().join("src/excluded")).expect("excluded dir");
    fs::write(
        project.path().join("schema/main.lgs"),
        "used\nvalue\ndynamic { one two }\nignored\nexcluded_only\nunused\n",
    )
    .expect("schema");
    fs::write(
        project.path().join("locales/main/en.lgl"),
        "used = Used\nvalue = Value\ndynamic {\n  one = One\n  two = Two\n}\n\
         ignored = Ignored\nexcluded_only = Excluded\nunused = Unused\n",
    )
    .expect("locale");
    fs::write(
        project.path().join("src/routes/+page.svelte"),
        r#"<script lang="ts">
          import { l as messages } from "$lib/generated/linguini/svelte";
          const value = messages.main.value;
          const selected = messages.main.dynamic[key];
        </script>
        <h1>{messages.main.used()}</h1>
        "#,
    )
    .expect("application source");
    fs::write(
        project.path().join("src/excluded/generated.ts"),
        "l.main.excluded_only();\n",
    )
    .expect("excluded application source");
    project
}

fn machine_diagnostic_project() -> TempDir {
    let project = TempDir::new().expect("temp project");
    fs::write(
        project.path().join("linguini.toml"),
        r#"[project]
name = "shop"
default_locale = "en"
locales = ["en", "ru"]

[paths]
schema = "schema"
locale = "locales"
"#,
    )
    .expect("config");
    let schema_dir = project.path().join("schema");
    let locale_dir = project.path().join("locales/shop");
    fs::create_dir_all(&schema_dir).expect("schema dir");
    fs::create_dir_all(&locale_dir).expect("locale dir");
    fs::write(schema_dir.join("shop.lgs"), "delivery\ncounted\n").expect("valid schema");
    fs::write(schema_dir.join("broken.lgs"), "broken(value: String\n").expect("invalid schema");
    fs::write(
        locale_dir.join("en.lgl"),
        "delivery = Delivered\ndelivery = Duplicate\n",
    )
    .expect("default locale");
    fs::write(locale_dir.join("ru.lgl"), "delivery = Доставлено\n").expect("secondary locale");
    project
}

#[test]
fn build_emits_owned_trees_at_each_output_depth_with_original_source_maps() {
    let project = TempDir::new().expect("temp project");
    linguini()
        .current_dir(project.path())
        .arg("init")
        .assert()
        .success();
    fs::write(
        project.path().join("schema/main.lgs"),
        "greeting(name: String)\n",
    )
    .unwrap();
    fs::create_dir_all(project.path().join("locales/main")).unwrap();
    let locale = project.path().join("locales/main/en.lgl");
    fs::write(&locale, "greeting = Hello {name}\n").unwrap();
    let build = || {
        linguini()
            .current_dir(project.path())
            .args([
                "build",
                "--emit-dir",
                "dist/server/generated",
                "--emit-dir",
                "dist/server/generated",
            ])
            .assert()
            .success()
    };
    let result = build();
    assert_eq!(
        String::from_utf8_lossy(&result.get_output().stdout)
            .matches("replaced generated tree:")
            .count(),
        2
    );
    let primary = project.path().join("src/generated/linguini");
    let emitted = project.path().join("dist/server/generated");
    fs::write(emitted.join("notes.txt"), "user output").unwrap();
    fs::write(&locale, "greeting = Updated {name}\n").unwrap();
    build();
    assert_eq!(
        fs::read_to_string(emitted.join("notes.txt")).unwrap(),
        "user output"
    );
    let owned = fs::read_to_string(primary.join(".linguini-generated-manifest")).unwrap();
    assert_eq!(
        owned,
        fs::read_to_string(emitted.join(".linguini-generated-manifest")).unwrap()
    );
    for path in owned.lines().skip(1).filter(|path| !path.ends_with(".map")) {
        assert_eq!(
            fs::read(primary.join(path)).unwrap(),
            fs::read(emitted.join(path)).unwrap(),
            "same generated module {path}"
        );
    }
    assert_codegen_source_maps(&primary);
    assert_codegen_source_maps(&emitted);
}

#[test]
fn declaration_emission_updates_types_without_publishing_or_removing_runtime() {
    let project = TempDir::new().unwrap();
    linguini()
        .current_dir(project.path())
        .arg("init")
        .assert()
        .success();
    let schema = project.path().join("schema/main.lgs");
    let locale = project.path().join("locales/main/en.lgl");
    fs::create_dir_all(locale.parent().unwrap()).unwrap();
    fs::write(&schema, "greeting(name: String)\n").unwrap();
    fs::write(&locale, "greeting = Hello {name}\n").unwrap();
    let build = |flag| {
        linguini()
            .current_dir(project.path())
            .args(["build", flag, "dist/types/generated"])
            .assert()
            .success();
    };
    build("--emit-declaration-dir");
    let primary = project.path().join("src/generated/linguini");
    let emitted = project.path().join("dist/types/generated");
    let manifest = || fs::read_to_string(emitted.join(".linguini-generated-manifest")).unwrap();
    assert!(manifest()
        .lines()
        .skip(1)
        .all(|path| path.ends_with(".d.ts") || path.ends_with(".d.ts.map")));
    assert!(emitted.join("index.d.ts").exists());
    assert!(!emitted.join("index.js").exists());
    assert_codegen_source_maps(&emitted);

    build("--emit-dir");
    let runtime = fs::read(emitted.join("locales/en/main.js")).unwrap();
    let runtime_time = fs::metadata(emitted.join("locales/en/main.js"))
        .unwrap()
        .modified()
        .unwrap();
    fs::write(&schema, "greeting(user: String)\n").unwrap();
    fs::write(&locale, "greeting = Updated {user}\n").unwrap();
    build("--emit-declaration-dir");
    assert_eq!(
        fs::read(emitted.join("locales/en/main.js")).unwrap(),
        runtime
    );
    assert_eq!(
        fs::metadata(emitted.join("locales/en/main.js"))
            .unwrap()
            .modified()
            .unwrap(),
        runtime_time
    );
    assert_eq!(
        fs::read(emitted.join("messages.d.ts")).unwrap(),
        fs::read(primary.join("messages.d.ts")).unwrap()
    );
    assert!(manifest().contains("locales/en/main.js\n"));
    build("--emit-dir");
    assert_ne!(
        fs::read(emitted.join("locales/en/main.js")).unwrap(),
        runtime
    );
    assert_codegen_source_maps(&emitted);
}

#[test]
fn invalid_additional_outputs_fail_before_changing_the_primary_tree() {
    let container = TempDir::new().unwrap();
    let root = container.path().join("app");
    fs::create_dir(&root).unwrap();
    linguini().current_dir(&root).arg("init").assert().success();
    fs::write(root.join("schema/main.lgs"), "greeting\n").unwrap();
    fs::create_dir_all(root.join("locales/main")).unwrap();
    let locale = root.join("locales/main/en.lgl");
    fs::write(&locale, "greeting = Original\n").unwrap();
    linguini()
        .current_dir(&root)
        .arg("build")
        .assert()
        .success();
    let generated = root.join("src/generated/linguini");
    let owned = fs::read_to_string(generated.join(".linguini-generated-manifest")).unwrap();
    let original = owned
        .lines()
        .skip(1)
        .map(|path| (path, fs::read(generated.join(path)).unwrap()))
        .collect::<Vec<_>>();
    fs::write(&locale, "greeting = Changed\n").unwrap();
    for output in [
        "../outside",
        "schema/nested",
        "src/generated",
        "src/generated/linguini/nested",
    ] {
        linguini()
            .current_dir(&root)
            .args(["build", "--emit-dir", output])
            .assert()
            .failure();
        for (path, contents) in &original {
            assert_eq!(
                fs::read(generated.join(path)).unwrap(),
                *contents,
                "no primary mutation for {output}: {path}"
            );
        }
    }
    assert!(!container.path().join("outside").exists());
}

fn assert_codegen_source_maps(directory: &Path) {
    for entry in fs::read_dir(directory).expect("generated directory") {
        let path = entry.expect("generated entry").path();
        if path.is_dir() {
            assert_codegen_source_maps(&path);
            continue;
        }
        if path.extension().is_none_or(|extension| extension != "map") {
            continue;
        }
        let map: Value = serde_json::from_str(&fs::read_to_string(&path).expect("source map"))
            .expect("map JSON");
        let module_name = path
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .strip_suffix(".map")
            .unwrap();
        assert!(map["file"].as_str().unwrap().ends_with(module_name));
        let code = fs::read_to_string(path.with_file_name(module_name)).expect("paired module");
        assert!(code.ends_with(&format!("//# sourceMappingURL={module_name}.map\n")));
        let sources = map["sources"].as_array().unwrap();
        let contents = map["sourcesContent"].as_array().unwrap();
        assert_eq!(sources.len(), contents.len());
        for (source, content) in sources.iter().zip(contents) {
            let source = path.parent().unwrap().join(source.as_str().unwrap());
            assert_eq!(
                fs::read_to_string(source).expect("map resolves original source"),
                content.as_str().unwrap()
            );
        }
    }
}

#[test]
fn runtime_policy_does_not_select_native_output_and_bindings_have_no_web_runtime() {
    let project = TempDir::new().unwrap();
    fs::create_dir_all(project.path().join("schema")).unwrap();
    fs::create_dir_all(project.path().join("locale/main")).unwrap();
    fs::create_dir_all(project.path().join("src")).unwrap();
    fs::write(
        project.path().join("linguini.toml"),
        concat!(
            "[project]\nname = \"modules\"\ndefault_locale = \"en\"\nlocales = [\"en\"]\n",
            "[paths]\nschema = \"schema\"\nlocale = \"locale\"\n",
            "[targets.ts]\nout = \"generated\"\n[targets.ts.bundler]\nsources = [\"src\"]\n",
        ),
    )
    .unwrap();
    fs::write(project.path().join("schema/main.lgs"), "title\n").unwrap();
    fs::write(project.path().join("locale/main/en.lgl"), "title = Hello\n").unwrap();
    fs::write(
        project.path().join("src/app.js"),
        "export const app = true;\n",
    )
    .unwrap();
    linguini()
        .current_dir(project.path())
        .arg("build")
        .assert()
        .success();
    let manifest = project.path().join("generated/bundler/manifest.json");
    let plain: Value = serde_json::from_str(&fs::read_to_string(&manifest).unwrap()).unwrap();
    assert_eq!(plain["runtime_helpers"], serde_json::json!({}));
    assert!(!project
        .path()
        .join("generated/svelte-locale.svelte.js")
        .exists());
    let index = fs::read(project.path().join("generated/index.js")).unwrap();
    for policy in [
        "throw new Error('never evaluate project runtime config');",
        "export const cookie = 'CHANGED';",
    ] {
        fs::write(project.path().join("linguini.config.mjs"), policy).unwrap();
        fs::write(
            project.path().join("linguini.modules.json"),
            "invalid retired transport",
        )
        .unwrap();
        linguini()
            .current_dir(project.path())
            .args(["build", "--format", "json"])
            .assert()
            .success();
        assert_eq!(
            fs::read(project.path().join("generated/index.js")).unwrap(),
            index
        );
    }
    linguini()
        .current_dir(project.path())
        .args([
            "build",
            "--svelte",
            "--svelte-host-module",
            "@antepodeum/linguini-sveltekit/client",
        ])
        .assert()
        .success();
    assert!(project.path().join("generated/svelte.js").exists());
    let locale =
        fs::read_to_string(project.path().join("generated/svelte-locale.svelte.js")).unwrap();
    assert!(locale.contains("@antepodeum/linguini-sveltekit/client"));
    for forbidden in [
        "web",
        "web.js",
        "sveltekit.js",
        "sveltekit-control.js",
        "svelte-effects.svelte.js",
        "svelte-control.js",
    ] {
        assert!(
            !project.path().join("generated").join(forbidden).exists(),
            "unexpected runtime artifact: {forbidden}"
        );
    }
    let baseline = fs::read(&manifest).unwrap();
    for args in [
        vec!["build", "--module-plan-stdin"],
        vec!["build", "--svelte-host-module", "missing-svelte-flag"],
    ] {
        linguini()
            .current_dir(project.path())
            .args(args)
            .assert()
            .failure();
        assert_eq!(fs::read(&manifest).unwrap(), baseline);
    }
}

#[test]
fn callable_receivers_pass_check_build_and_preview() {
    let project = TempDir::new().unwrap();
    fs::write(project.path().join("linguini.toml"), "[project]\nname=\"callable\"\ndefault_locale=\"en\"\nlocales=[\"en\"]\n[paths]\nschema=\"schema\"\nlocale=\"locales\"\n[targets.ts]\nout=\"generated\"\n").unwrap();
    fs::write(project.path().join("package.json"), "{\"type\":\"module\"}").unwrap();
    fs::create_dir_all(project.path().join("schema")).unwrap();
    fs::create_dir_all(project.path().join("locales/main")).unwrap();
    fs::write(
        project.path().join("schema/main.lgs"),
        "enum Fruit { apple }\ntype Item = Fruit\nroot(fruit: Item, count: Number)\n",
    )
    .unwrap();
    let locale = "impl Fruit { apple { one => apple\n_ => apples\nlabel = Apple } }\nfn Forward(item: Item, count: Number) { _ => {item(count)} }\nroot = {fruit(count)}|{Forward(fruit,count)}|{fn(item: fruit) { _ => {item(count)} }}|{fruit.label}\n";
    let locale_path = project.path().join("locales/main/en.lgl");
    fs::write(&locale_path, locale).unwrap();
    for command in ["check", "build"] {
        linguini()
            .current_dir(project.path())
            .args([command, "--format", "json"])
            .assert()
            .success()
            .stderr("");
    }
    let execution = std::process::Command::new("node").current_dir(project.path()).args(["--input-type=module","--eval", "const {lgl}=await import('./generated/index.js'); console.log(JSON.stringify([lgl.main.root('apple',1),lgl.main.root({fruit:'apple',count:2})]));"]).output().unwrap();
    assert!(
        execution.status.success(),
        "{}",
        String::from_utf8_lossy(&execution.stderr)
    );
    assert_eq!(
        String::from_utf8(execution.stdout).unwrap().trim(),
        r#"["apple|apple|apple|Apple","apples|apples|apples|Apple"]"#
    );
    linguini()
        .current_dir(project.path())
        .arg("generate")
        .assert()
        .success()
        .stdout(contains("=> apple|apple|apple|Apple"))
        .stdout(contains("=> apples|apples|apples|Apple"));
    let baseline = fs::read(project.path().join("generated/index.js")).unwrap();
    for (invalid, expected) in [
        ("fruit()", "linguini.call_arity"),
        ("fruit(fruit.label)", "linguini.type_mismatch"),
    ] {
        fs::write(&locale_path, locale.replacen("fruit(count)", invalid, 1)).unwrap();
        linguini()
            .current_dir(project.path())
            .args(["build", "--format", "json"])
            .assert()
            .failure()
            .stdout(contains(expected))
            .stderr("");
        assert_eq!(
            fs::read(project.path().join("generated/index.js")).unwrap(),
            baseline
        );
    }
}

#[test]
fn namespace_qualification_preserves_parameters_and_same_named_function_calls() {
    let project = TempDir::new().unwrap();
    fs::write(
        project.path().join("linguini.toml"),
        "[project]\nname=\"scope\"\ndefault_locale=\"en\"\nlocales=[\"en\"]\n\
         [paths]\nschema=\"schema\"\nlocale=\"locales\"\n\
         [targets.ts]\nout=\"generated\"\n",
    )
    .unwrap();
    fs::write(project.path().join("package.json"), "{\"type\":\"module\"}").unwrap();
    fs::create_dir_all(project.path().join("schema/shop")).unwrap();
    fs::create_dir_all(project.path().join("locales/shop/checkout")).unwrap();
    fs::write(
        project.path().join("schema/shop/checkout.lgs"),
        "enum Fruit { apple }\ntype Item = Fruit\n\
         direct(helper: Item, count: Number)\n\
         forwarded(helper: Item, count: Number)\n\
         inline(helper: Item, count: Number)\n\
         mapped(fruit: Item)\n",
    )
    .unwrap();
    fs::write(
        project.path().join("locales/shop/checkout/en.lgl"),
        "impl Fruit { apple {\n\
           tag = Apple\n\
           form label(selected: Fruit) {\n\
             apple => {selected} / {selected(selected)}\n\
             _ => {selected} / {selected(selected)}\n\
           }\n\
         } }\n\
         fn helper(count: Number) { _ => {count} }\n\
         fn selected(value: Fruit) { _ => {value} }\n\
         fn Forward(helper: Item, count: Number) { _ => {helper} / {helper.tag} / {helper(count)} }\n\
         direct = {helper} / {helper.tag} / {helper(count)}\n\
         forwarded = {Forward(helper,count)}\n\
         inline = {fn(helper: helper) { _ => {helper} / {helper.tag} / {helper(count)} }}\n\
         mapped = {fruit.label(fruit)}\n",
    ).unwrap();
    for command in ["check", "build"] {
        linguini()
            .current_dir(project.path())
            .args([command, "--format", "json"])
            .assert()
            .success()
            .stderr("");
    }
    let execution = std::process::Command::new("node")
        .current_dir(project.path())
        .args(["--input-type=module", "--eval", r#"
import assert from 'node:assert/strict';
const {lgl}=await import('./generated/index.js');
for (const message of [lgl.shop.checkout.direct,lgl.shop.checkout.forwarded,lgl.shop.checkout.inline]) {
  assert.equal(message('apple',2),'apple / Apple / 2');
  assert.equal(message({helper:'apple',count:1}),'apple / Apple / 1');
  const seen=[];
  const item={ [Symbol.toPrimitive](hint) { seen.push('item:'+hint); return 'apple'; } };
  const count={ [Symbol.toPrimitive](hint) { seen.push('count:'+hint); return '2'; } };
  const args=Object.defineProperties({}, {
    count:{enumerable:true,get() {seen.push('get count');return count;}},
    helper:{enumerable:true,get() {seen.push('get helper');return item;}}
  });
  assert.equal(message(args),'apple / Apple / 2');
  assert.deepEqual(seen,['get helper','get count','item:string','item:string','count:string']);
  const failure=new Error('conversion failed');
  assert.throws(()=>message({helper:{[Symbol.toPrimitive]() {throw failure;}},count:1}),error=>error===failure);
}
assert.equal(lgl.shop.checkout.mapped('apple'),'apple / apple');
assert.equal(lgl.shop.checkout.mapped({fruit:'apple'}),'apple / apple');
console.log('verified');
"#]).output().unwrap();
    assert!(
        execution.status.success(),
        "{}",
        String::from_utf8_lossy(&execution.stderr)
    );
    assert_eq!(
        String::from_utf8(execution.stdout).unwrap().trim(),
        "verified"
    );
    linguini()
        .current_dir(project.path())
        .arg("generate")
        .assert()
        .success()
        .stdout(contains("apple / Apple / 1"))
        .stdout(contains("apple / Apple / 2"))
        .stdout(contains("=> apple / apple"));
}

#[test]
fn classified_plural_values_pass_native_and_physical_function_and_form_calls() {
    let project = TempDir::new().unwrap();
    fs::write(
        project.path().join("linguini.toml"),
        "[project]\nname=\"plural-forward\"\ndefault_locale=\"en\"\nlocales=[\"en\",\"ru\"]\n\
         [paths]\nschema=\"schema\"\nlocale=\"locales\"\n\
         [targets.ts]\nout=\"generated\"\n\
         [targets.ts.bundler]\nsources=[\"src\"]\nlocale_loading=\"dynamic\"\n",
    )
    .unwrap();
    fs::write(project.path().join("package.json"), "{\"type\":\"module\"}").unwrap();
    for directory in ["schema", "locales/main", "src"] {
        fs::create_dir_all(project.path().join(directory)).unwrap();
    }
    fs::write(project.path().join("src/index.js"), "export {};\n").unwrap();
    fs::write(
        project.path().join("schema/main.lgs"),
        "enum Fruit { apple }\nsummary(fruit: Fruit, count: Number)\n",
    )
    .unwrap();
    let locale = concat!(
        "fn Echo(value: Plural) { _ => {value} }\n",
        "fn Forward(value: Plural) { _ => {Echo(value)} }\n",
        "fn Numeric(value: Number) { _ => {value} }\n",
        "impl Fruit { apple { one => ONE\n_ => OTHER\n",
        "form nom(Plural) { one => ONE_NOM\n_ => OTHER_NOM\n} } }\n",
        "summary = {Echo(Plural(count))}|{Forward(Plural(count))}|",
        "{fruit(Plural(count))}|{fruit.nom(Plural(count))}|",
        "{fn(value: Plural(count)) { _ => {Echo(value)} }}\n",
    );
    for language in ["en", "ru"] {
        fs::write(
            project.path().join(format!("locales/main/{language}.lgl")),
            locale,
        )
        .unwrap();
    }
    for command in ["check", "build"] {
        linguini()
            .current_dir(project.path())
            .args([command, "--format", "json"])
            .assert()
            .success()
            .stderr("");
    }
    let execution = std::process::Command::new("node")
        .current_dir(project.path())
        .args(["--input-type=module", "--eval", r#"
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
const {createLinguini,prepareLinguini}=await import('./generated/index.js');
const manifest=JSON.parse(await readFile('./generated/bundler/manifest.json','utf8'));
for (const locale of ['en','ru']) {
  await prepareLinguini(locale);
  const path=manifest.messages['main.summary'].locales[locale].module;
  const physical=(await import('./generated/'+path)).message;
  for (const message of [createLinguini(locale).main.summary,physical]) {
    const original = RegExp.prototype.exec;
    let parses = 0;
    RegExp.prototype.exec = function (text) {
      if (text === '000001') parses++;
      return original.call(this,text);
    };
    try {
      assert.equal(message('apple','000001'),'one|one|ONE|ONE_NOM|one');
      assert.equal(parses,1);
      assert.equal(message({fruit:'apple',count:'000001'}),'one|one|ONE|ONE_NOM|one');
      assert.equal(parses,2);
    } finally { RegExp.prototype.exec = original; }
    let reads = 0;
    const varying = {toString() { return String(++reads); }};
    assert.equal(message('apple',varying),locale === 'en'
      ? 'one|other|OTHER|OTHER_NOM|other' : 'one|few|OTHER|OTHER_NOM|many');
    assert.equal(reads,5);
  }
  for (const count of [1,2,1.5]) {
    const category=count===1?'one':locale==='ru'&&count===2?'few':'other';
    const expected=[category,category,count===1?'ONE':'OTHER',count===1?'ONE_NOM':'OTHER_NOM',category].join('|');
    for (const message of [createLinguini(locale).main.summary,physical]) {
      assert.equal(message('apple',count),expected);
      assert.equal(message({count,fruit:'apple'}),expected);
    }
  }
}
console.log('verified');
"#]).output().unwrap();
    assert!(
        execution.status.success(),
        "{}",
        String::from_utf8_lossy(&execution.stderr)
    );
    assert_eq!(
        String::from_utf8(execution.stdout).unwrap().trim(),
        "verified"
    );
    linguini()
        .current_dir(project.path())
        .arg("generate")
        .assert()
        .success()
        .stdout(contains("=> one|one|ONE|ONE_NOM|one"))
        .stdout(contains("=> few|few|OTHER|OTHER_NOM|few"))
        .stdout(contains("=> other|other|OTHER|OTHER_NOM|other"));
    let baseline = fs::read(project.path().join("generated/index.js")).unwrap();
    for invalid in [
        "Echo(fruit)",
        "Numeric(Plural(count))",
        "Plural(Plural(count))",
    ] {
        let source = locale.replace("Echo(Plural(count))", invalid);
        fs::write(project.path().join("locales/main/en.lgl"), source).unwrap();
        linguini()
            .current_dir(project.path())
            .args(["build", "--format", "json"])
            .assert()
            .failure()
            .stdout(contains("linguini.type_mismatch"))
            .stderr("");
        assert_eq!(
            fs::read(project.path().join("generated/index.js")).unwrap(),
            baseline
        );
    }
}

#[test]
fn fix_extends_existing_groups_without_duplicating_or_reformatting_them() {
    let project = TempDir::new().unwrap();
    let root = project.path();
    linguini().current_dir(root).arg("init").assert().success();
    fs::create_dir_all(root.join("locales/shop")).unwrap();
    let schema = root.join("schema/shop.lgs");
    let locale = root.join("locales/shop/en.lgl");
    fs::write(
        &schema,
        "cart { title details { price tax } more { a b } }\nbye\n",
    )
    .unwrap();
    let original = "cart {\r\n  details {\r\n    price = Old\r\n  }\r\n}\r\n";
    fs::write(&locale, original).unwrap();
    linguini()
        .current_dir(root)
        .args(["fix", "--all"])
        .assert()
        .success();
    let updated = fs::read_to_string(&locale).unwrap();
    assert!(
        updated.starts_with("cart {\r\n  details {\r\n    price = Old\r\n    tax = TODO\r\n  }")
    );
    assert_eq!(updated.matches("cart {").count(), 1);
    assert_eq!(updated.matches("details {").count(), 1);
    assert!(updated.contains("  more {\r\n    a = TODO\r\n    b = TODO\r\n  }"));
    assert!(updated.contains("  title = TODO\r\n"));
    assert!(updated.ends_with("bye = TODO\r\n"));
    assert!(!updated.replace("\r\n", "").contains('\n'));
    linguini().current_dir(root).arg("check").assert().success();
    linguini()
        .current_dir(root)
        .args(["fix", "--all"])
        .assert()
        .success();
    assert_eq!(fs::read_to_string(&locale).unwrap(), updated);
    for (signature, text) in [
        ("cart { title }", "cart = Existing"),
        ("cart", "let cart = Existing"),
        ("cart", "cart { title = Existing\n}"),
        ("cart\ncart", "old = Existing"),
    ] {
        fs::write(&schema, format!("{signature}\n")).unwrap();
        fs::write(&locale, text).unwrap();
        linguini()
            .current_dir(root)
            .args(["fix", "--all"])
            .assert()
            .failure();
        assert_eq!(fs::read_to_string(&locale).unwrap(), text);
    }
}
