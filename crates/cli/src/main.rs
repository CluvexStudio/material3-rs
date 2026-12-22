mod android;
mod new;
mod zip;

use std::ffi::OsStr;
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};

const USAGE: &str = "\
Creates applications with material3 and packs them for Android

Usage: cargo material new PATH        Create an application
       cargo material apk [OPTIONS]   Pack an application for Android
       cargo material run [OPTIONS]   Pack it, then install and start it on a device

Options:
  -p, --package NAME     Package to build, if there are several
      --release          Optimize and use the key in MATERIAL_KEYSTORE, if it is set
      --arch NAME        arm64, x86_64, arm or x86; may be repeated. By default, what the
                         device needs, or arm64
      --device SERIAL    Device to run on, as listed by `adb devices`

The application is described in its Cargo.toml:

  [package.metadata.material]
  id = \"org.example.app\"          # required
  name = \"My app\"                 # by default the name of the package
  icon = \"icon.png\"               # 512 x 512 pixels or more
  icon-background = \"#4a5c92\"     # Fills the shape that the device gives to icons
  permissions = [\"INTERNET\"]
  version-code = 1                # by default made of the version
  min-sdk = 26
  target-sdk = 36

The Android SDK and its NDK are searched in ANDROID_HOME and in the usual places. To sign a
release, set MATERIAL_KEYSTORE to the file with your key and MATERIAL_KEYSTORE_PASSWORD.
";

type Result<T = ()> = std::result::Result<T, String>;

#[derive(Default)]
struct Options {
    package: Option<String>,
    release: bool,
    archs: Vec<String>,
    device: Option<String>,
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).skip_while(|a| a == "material").collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let result = match arguments[..] {
        [] | ["help" | "--help" | "-h", ..] => {
            print!("{USAGE}");
            Ok(())
        }
        ["new", path] => new::create(&PathBuf::from(path)),
        ["apk", ref rest @ ..] => options(rest).and_then(|options| {
            let apk = android::pack(&options)?;
            println!("{}", apk.path.display());
            Ok(())
        }),
        ["run", ref rest @ ..] => options(rest).and_then(android::run),
        _ => Err(format!("unknown command\n\n{USAGE}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn options(arguments: &[&str]) -> Result<Options> {
    let mut options = Options::default();
    let mut arguments = arguments.iter();
    while let Some(&argument) = arguments.next() {
        let mut value = || {
            let value = arguments.next().ok_or(format!("{argument} needs a value"))?;
            Ok::<_, String>(value.to_string())
        };
        match argument {
            "-p" | "--package" => options.package = Some(value()?),
            "--release" => options.release = true,
            "--arch" => options.archs.push(value()?),
            "--device" => options.device = Some(value()?),
            _ => return Err(format!("unknown option {argument}\n\n{USAGE}")),
        }
    }
    Ok(options)
}

fn output(command: &mut Command) -> Result<Vec<u8>> {
    let name = command.get_program().to_owned();
    let output = command.stderr(Stdio::inherit()).output();
    let output = output.map_err(|e| format!("cannot run {}: {e}", name.display()))?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(format!("{} has failed", program_name(&name)))
    }
}

fn text(command: &mut Command) -> Result<String> {
    Ok(String::from_utf8_lossy(&output(command)?).trim().to_owned())
}

fn program_name(path: &OsStr) -> String {
    let name = std::path::Path::new(path).file_name().unwrap_or(path);
    name.to_string_lossy().into_owned()
}
