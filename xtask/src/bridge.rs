use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

pub fn compile(root: &Path) -> Result<(), String> {
    let sdk = crate::android_sdk();
    let java = env::var_os("JAVA_HOME").map_or("/opt/android-studio/jbr".into(), PathBuf::from);
    let platform = sdk.join("platforms/android-36/android.jar");
    let d8 = sdk.join("build-tools/36.0.0/d8");

    let directory = root.join("crates/material3/android");
    let classes = root.join("target/bridge");
    if classes.exists() {
        fs::remove_dir_all(&classes).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(&classes).map_err(|e| e.to_string())?;
    let mut javac = Command::new(java.join("bin/javac"));
    javac.args(["--release", "11", "-Xlint:-options", "-nowarn", "-classpath"]).arg(&platform);
    run(javac.arg("-d").arg(&classes).arg(directory.join("Bridge.java")))?;

    let files = fs::read_dir(classes.join("material3")).map_err(|e| e.to_string())?;
    let mut files: Vec<_> = files.flatten().map(|file| file.path()).collect();
    files.sort();
    let mut d8 = Command::new(d8);
    d8.env("JAVA_HOME", &java).args(["--release", "--min-api", "26", "--lib"]).arg(&platform);
    run(d8.arg("--output").arg(&classes).args(files))?;
    let dex = directory.join("bridge.dex");
    let size = fs::copy(classes.join("classes.dex"), &dex).map_err(|e| e.to_string())?;
    println!("{size} bytes -> {}", dex.display());
    Ok(())
}

fn run(command: &mut Command) -> Result<(), String> {
    let name = command.get_program().to_string_lossy().into_owned();
    let status = command.status().map_err(|e| format!("{name}: {e}"))?;
    status.success().then_some(()).ok_or_else(|| format!("{name} has failed"))
}
