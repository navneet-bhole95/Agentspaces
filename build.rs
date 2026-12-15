// Ship rules in the binary. Adding a rule file doesn't require editing a registry.
use std::{env, fs, path::PathBuf};
fn main() {
    let root = "src/bernard/index/providers";
    println!("cargo:rerun-if-changed={root}");
    let mut files: Vec<_> = fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|p| p.extension().is_some_and(|s| s == "scm"))
        .collect();
    files.sort();
    let mut code = String::from("vec![\n");
    for path in files {
        let name = path.file_stem().unwrap().to_str().unwrap();
        let text = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        let (header, body) = text.split_once('\n').unwrap();
        let mut fields = header.strip_prefix("; ").unwrap().split_whitespace();
        let key = fields.next().unwrap();
        let targets = fields.collect::<Vec<_>>();
        assert!(!targets.is_empty());
        let grammar = if key == "framework" {
            "None".to_owned()
        } else {
            assert!(
                key.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == ':')
            );
            format!("Some(tree_sitter_{key}.into())")
        };
        code.push_str(&format!(
            "Rule {{name:{name:?}, grammar:{grammar}, targets:&{targets:?}, source:{body:?}}},\n"
        ));
    }
    code.push(']');
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("providers.rs"),
        code,
    )
    .unwrap();
}
