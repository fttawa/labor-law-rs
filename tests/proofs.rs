use labor_law_rs::proofs::PROOFS;
use std::{env, fs, path::PathBuf, process::Command};

#[test]
fn compiler_catches_the_six_edits() {
    let temp = env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| PathBuf::from("target"), PathBuf::from)
        .join("proofs")
        .join(std::process::id().to_string());
    fs::create_dir_all(&temp).unwrap();
    let temp = temp.canonicalize().unwrap();
    assert_eq!(PROOFS.len(), 6);
    for p in PROOFS {
        let input = temp.join(format!("proof_{}.rs", p.number));
        fs::write(&input, p.program()).unwrap();
        let out = Command::new("rustc")
            .env("TEMP", &temp)
            .env("TMP", &temp)
            .args([
                "--edition=2024",
                "--emit=metadata",
                "--color=never",
                "--out-dir",
            ])
            .arg(&temp)
            .arg(&input)
            .output()
            .unwrap();
        let diagnostics = String::from_utf8_lossy(&out.stderr);
        assert!(
            !out.status.success() && diagnostics.contains(&format!("[{}]", p.error)),
            "{}\n{diagnostics}",
            p.question
        );
        fs::remove_file(input).unwrap();
    }
    fs::remove_dir(temp).unwrap();
}
