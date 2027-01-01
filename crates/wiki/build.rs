//! Lists the pages of `docs/wiki` for `include_str!`: English at its top, a translation in its language's folder.

use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

fn main() -> io::Result<()> {
    let wiki = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/wiki").canonicalize()?;
    println!("cargo:rerun-if-changed={}", wiki.display());
    let mut index = fs::File::create(PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("pages.rs"))?;
    writeln!(index, "&[")?;
    list(&wiki, "en", &mut index)?;
    for entry in fs::read_dir(&wiki)? {
        let folder = entry?.path();
        if folder.is_dir() {
            list(&folder, folder.file_name().unwrap().to_str().unwrap(), &mut index)?;
        }
    }
    writeln!(index, "]")
}

fn list(folder: &Path, language: &str, index: &mut fs::File) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let file = entry?.path();
        if file.extension().is_some_and(|extension| extension == "md") {
            writeln!(index, "({language:?}, {:?}, include_str!({file:?})),", file.file_stem().unwrap())?;
        }
    }
    Ok(())
}
