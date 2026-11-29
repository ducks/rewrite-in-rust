use std::{env, fs, path::Path};
fn collect(path: &Path, output: &mut Vec<String>) {
    for entry in fs::read_dir(path).expect("bundle directory") {
        let entry = entry.expect("bundle entry");
        let ty = entry.file_type().expect("bundle type");
        assert!(!ty.is_symlink(), "bundle must not contain symlinks");
        if ty.is_dir() {
            collect(&entry.path(), output);
        } else {
            output.push(
                entry
                    .path()
                    .to_str()
                    .expect("UTF-8 bundle path")
                    .replace('\\', "/"),
            );
        }
    }
}
fn main() {
    let mut files = vec!["skills.json".to_owned()];
    for dir in ["skills", "guides", "templates"] {
        println!("cargo:rerun-if-changed={dir}");
        collect(Path::new(dir), &mut files);
    }
    println!("cargo:rerun-if-changed=skills.json");
    files.sort();
    let root = env::var("CARGO_MANIFEST_DIR").unwrap();
    let mut code = String::from("pub const FILES: &[(&str, &str)] = &[\n");
    for path in files {
        code.push_str(&format!(
            "({path:?}, include_str!({:?})),\n",
            format!("{root}/{path}")
        ));
    }
    code.push_str("];\n");
    fs::write(
        Path::new(&env::var("OUT_DIR").unwrap()).join("bundle.rs"),
        code,
    )
    .unwrap();
}
