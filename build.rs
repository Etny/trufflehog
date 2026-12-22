use std::{env, path::PathBuf};

// All this just so I can check if we compiled in performance mode...
fn main() {
    println!("cargo::rustc-check-cfg=cfg(perf_profile)");

    if let Ok(dir) = env::var("OUT_DIR") {
        let path = PathBuf::from(dir);
        // Apparently this is the normal way to do this????
        // And also, the path differs per machine???
        let anc = path.ancestors().skip(2);
        if anc
            .take(2)
            .any(|f| f.file_name() == Some("performance".as_ref()))
        {
            println!("cargo::rustc-cfg=perf_profile");
        }
    }
}
