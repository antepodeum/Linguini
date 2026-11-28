use super::*;

#[test]
fn alias_form_members_check_preview_build_and_execute_with_inheritance() {
    let project = temp_project_dir("alias-form-members").unwrap();
    fs::create_dir_all(project.path().join("schema")).unwrap();
    fs::create_dir_all(project.path().join("locales/main")).unwrap();
    fs::write(project.path().join("package.json"), "{\"type\":\"module\"}").unwrap();
    fs::write(project.path().join("linguini.toml"), "[project]\nname = \"form-aliases\"\ndefault_locale = \"en\"\nlocales = [\"en\", \"fr\"]\n[paths]\nschema = \"schema\"\nlocale = \"locales\"\n[targets.ts]\nout = \"generated\"\n").unwrap();
    fs::write(project.path().join("schema/main.lgs"), "enum Fruit { apple }\nenum Gender { male }\ntype Tone = Gender\ntype Voice = Tone\nroot(fruit: Fruit, value: String)\n").unwrap();
    let declarations = "impl Fruit { apple { Tone = male\nVoice = male } }\nform Pronoun(Gender) { male => He }\nfn Forward(tone: Tone) { _ => {Pronoun(tone)} }\n";
    let message = "root = {Pronoun(fruit.Tone)} / {Pronoun(fruit.Voice)} / {Forward(fruit.Voice)} / {fn(copy: fruit.Voice) { _ => {Pronoun(copy)} }}\n";
    let source = format!("{declarations}{message}");
    let locale = project.path().join("locales/main/en.lgl");
    fs::write(&locale, &source).unwrap();
    fs::write(
        project.path().join("locales/main/fr.lgl"),
        format!("form Pronoun(Gender) {{ male => Il }}\n{message}"),
    )
    .unwrap();
    check_project(project.path()).unwrap();
    let preview = generate_project_data(project.path()).unwrap();
    assert!(preview.contains("He / He / He / He"), "{preview}");
    assert!(preview.contains("Il / Il / Il / Il"), "{preview}");
    build_project(project.path()).unwrap();
    let output = project.path().join("generated/locales/en/main.js");
    let baseline = fs::read(&output).unwrap();
    build_project(project.path()).unwrap();
    assert_eq!(fs::read(&output).unwrap(), baseline);
    let execution = std::process::Command::new("node")
        .args([
            "--input-type=module",
            "-e",
            r#"
import assert from 'node:assert/strict';
import {pathToFileURL} from 'node:url';
const runtime=await import(pathToFileURL(process.argv[1]).href);
for(const [locale,expected] of [['en','He / He / He / He'],['fr','Il / Il / Il / Il']]) {
  await runtime.prepareLinguini(locale);
  const messages=runtime.createLinguini(locale).main;
  assert.equal(messages.root('apple','unused'),expected);
  assert.equal(messages.root({fruit:'apple',value:'unused'}),expected);
}
console.log('ok');
"#,
        ])
        .arg(project.path().join("generated/index.js"))
        .output()
        .unwrap();
    assert!(
        execution.status.success(),
        "{}",
        String::from_utf8_lossy(&execution.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&execution.stdout).trim(), "ok");
    for call in ["Pronoun(value)", "Forward(value)"] {
        fs::write(&locale, format!("{declarations}root = {{{call}}}\n")).unwrap();
        let error = check_project(project.path()).unwrap_err().to_string();
        assert!(error.contains("expects `Gender`, got `String`"), "{error}");
        assert!(build_project(project.path()).is_err());
        assert_eq!(fs::read(&output).unwrap(), baseline);
    }
}
