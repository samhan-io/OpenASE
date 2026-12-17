//! Stand-in game executable for the manual launch integration test.
use std::{env, fs};

fn main() {
    // Refuse to write anywhere except the temporary installation directory.
    let exe = env::current_exe().unwrap();
    assert_eq!(
        env::current_dir().unwrap().canonicalize().unwrap(),
        exe.parent().unwrap().canonicalize().unwrap()
    );
    let args: Vec<_> = env::args().skip(1).collect();
    fs::write("args.tmp", format!("{args:?}")).unwrap();
    fs::rename("args.tmp", "args.txt").unwrap();
}
