use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

use serde_json::Value;

use crate::zip::Archive;
use crate::{Options, Result, output, text};

const MIN_SDK: u64 = 26;
const TARGET_SDK: u64 = 36;

const ARCHS: [[&str; 4]; 4] = [
    ["arm64", "arm64-v8a", "aarch64-linux-android", "aarch64-linux-android"],
    ["x86_64", "x86_64", "x86_64-linux-android", "x86_64-linux-android"],
    ["arm", "armeabi-v7a", "armv7-linux-androideabi", "armv7a-linux-androideabi"],
    ["x86", "x86", "i686-linux-android", "i686-linux-android"],
];

pub struct Apk {
    pub path: PathBuf,
    id: String,
}

struct App {
    package: String,
    directory: PathBuf,
    target: PathBuf,
    library: String,
    id: String,
    name: String,
    icon: Option<PathBuf>,
    icon_background: Option<String>,
    permissions: Vec<String>,
    version: String,
    version_code: u64,
    min_sdk: u64,
    target_sdk: u64,
}

pub fn pack(options: &Options) -> Result<Apk> {
    let app = App::find(options.package.as_deref())?;
    let sdk = Sdk::find()?;
    let mut names: Vec<&str> = options.archs.iter().map(String::as_str).collect();
    if names.is_empty() {
        names.push("arm64");
    }

    let mode = if options.release { "release" } else { "debug" };
    let directory = app.target.join("material").join(mode).join(&app.package);
    let mut files = app.resources(&sdk, &directory, !options.release)?;
    for name in names {
        let arch = ARCHS.iter().find(|arch| arch[0] == name || arch[1] == name);
        let arch = arch.ok_or_else(|| format!("unknown architecture {name}"))?;
        let library = app.build(&sdk, arch, options.release)?;
        files.push((format!("lib/{}/lib{}.so", arch[1], app.library), library));
    }

    let mut archive = Archive::new();
    for (name, path) in &files {
        archive.add(name, &read(path)?);
    }
    let path = directory.join(format!("{}.apk", app.package));
    let mut file = fs::File::create(&path).map_err(|e| failed("write", &path, &e))?;
    archive.write(&mut file).map_err(|e| failed("write", &path, &e))?;
    sdk.sign(&path, options.release, app.min_sdk)?;
    Ok(Apk { path, id: app.id })
}

pub fn run(mut options: Options) -> Result {
    let sdk = Sdk::find()?;
    let adb = || {
        let mut command = Command::new(sdk.root.join("platform-tools/adb"));
        if let Some(device) = &options.device {
            command.args(["-s", device]);
        }
        command
    };
    if options.archs.is_empty() {
        let list = text(adb().args(["shell", "getprop", "ro.product.cpu.abilist"]))?;
        let best = list.split(',').next().unwrap_or_default().to_owned();
        options.archs.push(best);
    }
    let apk = pack(&options)?;
    output(adb().args(["install", "-r"]).arg(&apk.path))?;
    let activity = format!("{}/android.app.NativeActivity", apk.id);
    output(adb().args(["shell", "am", "start", "-W", "-S", "-n", &activity]))?;
    let process = text(adb().args(["shell", "pidof", &apk.id]))?;
    let mut log = adb();
    log.args(["logcat", "-v", "brief", "--pid", &process]);
    let status = log.status().map_err(|e| format!("cannot run adb: {e}"))?;
    status.success().then_some(()).ok_or_else(|| "the connection to the device was lost".into())
}

fn failed(action: &str, path: &Path, error: &std::io::Error) -> String {
    format!("cannot {action} {}: {error}", path.display())
}

fn read(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).map_err(|e| failed("read", path, &e))
}

fn write(path: &Path, content: impl AsRef<[u8]>) -> Result {
    let parent = path.parent().expect("files are inside of a directory");
    fs::create_dir_all(parent).map_err(|e| failed("create", parent, &e))?;
    fs::write(path, content).map_err(|e| failed("write", path, &e))
}

fn cargo() -> Command {
    Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

impl App {
    fn find(name: Option<&str>) -> Result<Self> {
        let json = output(cargo().args(["metadata", "--format-version", "1", "--no-deps"]))?;
        let metadata: Value = serde_json::from_slice(&json).map_err(|e| e.to_string())?;
        let packages = metadata["packages"].as_array().ok_or("there is no package here")?;
        let candidates: Vec<&Value> = packages
            .iter()
            .filter(|package| match name {
                Some(name) => package["name"] == name,
                None => !package["metadata"]["material"].is_null(),
            })
            .collect();
        let package = match candidates[..] {
            [package] => package,
            [] => {
                return Err(match name {
                    Some(name) => format!("there is no package {name}"),
                    None => "no package has a section [package.metadata.material]".into(),
                });
            }
            _ => {
                let names = candidates.iter().filter_map(|p| p["name"].as_str());
                let names = names.collect::<Vec<_>>().join(", ");
                return Err(format!("choose one with --package: {names}"));
            }
        };

        let string = |value: &Value| value.as_str().map(str::to_owned);
        let package_name = string(&package["name"]).unwrap_or_default();
        let settings = &package["metadata"]["material"];
        let manifest = PathBuf::from(package["manifest_path"].as_str().unwrap_or_default());
        let directory = manifest.parent().expect("a manifest is inside of a directory").to_owned();
        let is_library = |target: &&Value| {
            let kinds = target["kind"].as_array();
            kinds.is_some_and(|kinds| kinds.iter().any(|k| k == "lib" || k == "cdylib"))
        };
        let library = package["targets"].as_array().and_then(|t| t.iter().find(is_library));
        let library = library.and_then(|library| string(&library["name"])).ok_or_else(|| {
            format!("{package_name} needs a library with `material3::android_main!`")
        })?;
        let id = string(&settings["id"]).ok_or_else(|| {
            format!("{package_name} needs an `id` in [package.metadata.material]")
        })?;
        let version = string(&package["version"]).unwrap_or_default();
        let permissions = settings["permissions"].as_array().into_iter().flatten();
        let icon_background = string(&settings["icon-background"]);
        if let Some(color) = icon_background.as_ref().filter(|color| !is_color(color)) {
            return Err(format!(
                "`icon-background` is {color:?} instead of a colour like \"#4a5c92\""
            ));
        }
        Ok(Self {
            target: PathBuf::from(metadata["target_directory"].as_str().unwrap_or("target")),
            library: library.replace('-', "_"),
            name: string(&settings["name"]).unwrap_or_else(|| package_name.clone()),
            icon: settings["icon"].as_str().map(|icon| directory.join(icon)),
            icon_background,
            permissions: permissions.filter_map(string).collect(),
            version_code: settings["version-code"].as_u64().unwrap_or_else(|| {
                let parts = version.split(['.', '-']).map_while(|part| part.parse::<u64>().ok());
                parts.take(3).fold(0, |code, part| code * 100 + part).max(1)
            }),
            min_sdk: settings["min-sdk"].as_u64().unwrap_or(MIN_SDK).max(MIN_SDK),
            target_sdk: settings["target-sdk"].as_u64().unwrap_or(TARGET_SDK),
            package: package_name,
            directory,
            id,
            version,
        })
    }

    fn build(&self, sdk: &Sdk, arch: &[&str; 4], release: bool) -> Result<PathBuf> {
        let [_, _, target, compiler] = arch;
        let tool = |name: &str| sdk.compilers.join(name);
        let linker = tool(&format!("{compiler}{}-clang", self.min_sdk));
        if !linker.exists() {
            let ndk = sdk.compilers.display();
            return Err(format!("the NDK in {ndk} does not support version {}", self.min_sdk));
        }
        let variable = target.replace('-', "_");
        let mut command = cargo();
        command
            .current_dir(&self.directory)
            .args(["rustc", "--lib", "--crate-type", "cdylib", "--target", target])
            .args(["--package", &self.package, "--message-format", "json-render-diagnostics"])
            .env(format!("CARGO_TARGET_{}_LINKER", variable.to_uppercase()), &linker)
            .env(format!("CC_{variable}"), &linker)
            .env(format!("AR_{variable}"), tool("llvm-ar"))
            .env("CARGO_PROFILE_DEV_STRIP", "debuginfo");
        if release {
            command.arg("--release");
        }
        command.args(["--", "-C", "link-arg=-Wl,--pack-dyn-relocs=android"]);
        let messages = output(&mut command).map_err(|error| {
            format!(
                "{error}\n(The compiler for this target comes with `rustup target add {target}`.)"
            )
        })?;
        let file = messages.split(|byte| *byte == b'\n').rev().find_map(|line| {
            let message: Value = serde_json::from_slice(line).ok()?;
            let files = message["filenames"].as_array()?;
            files.iter().filter_map(Value::as_str).find(|f| f.ends_with(".so")).map(PathBuf::from)
        });
        file.ok_or_else(|| "cargo did not say where the library is".into())
    }

    fn resources(
        &self,
        sdk: &Sdk,
        directory: &Path,
        debug: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        let source = directory.join("source");
        let compiled = directory.join("compiled.zip");
        let out = directory.join("resources");
        for directory in [&source, &out] {
            if directory.exists() {
                fs::remove_dir_all(directory).map_err(|e| failed("remove", directory, &e))?;
            }
            fs::create_dir_all(directory).map_err(|e| failed("create", directory, &e))?;
        }
        let manifest = source.join("AndroidManifest.xml");
        write(&manifest, self.manifest(debug))?;
        for (values, theme) in [("values", "Light.NoActionBar"), ("values-night", "NoActionBar")] {
            let style = format!(
                "<resources><style name=\"App\" parent=\"@android:style/Theme.Material.{theme}\"/>\
                 </resources>"
            );
            write(&source.join("res").join(values).join("styles.xml"), style)?;
        }
        if let Some(icon) = &self.icon {
            let name = if self.icon_background.is_some() { "icon_front" } else { "icon" };
            write(&source.join(format!("res/mipmap-xxxhdpi/{name}.png")), read(icon)?)?;
        }
        if let Some(color) = self.icon_background.as_ref().filter(|_| self.icon.is_some()) {
            let icon = format!(
                r#"<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
  <background><color android:color="{color}"/></background>
  <foreground><inset android:drawable="@mipmap/icon_front" android:inset="16.7%"/></foreground>
</adaptive-icon>
"#
            );
            write(&source.join("res/mipmap-anydpi-v26/icon.xml"), icon)?;
        }

        let aapt = || Command::new(sdk.tools.join("aapt2"));
        output(
            aapt().arg("compile").arg("--dir").arg(source.join("res")).arg("-o").arg(&compiled),
        )?;
        output(
            aapt()
                .args(["link", "--output-to-dir", "--auto-add-overlay", "-o"])
                .arg(&out)
                .arg("--manifest")
                .arg(&manifest)
                .arg("-I")
                .arg(&sdk.platform)
                .arg(&compiled),
        )?;
        let mut files = Vec::new();
        collect(&out, "", &mut files).map_err(|e| failed("read", &out, &e))?;
        Ok(files)
    }

    fn manifest(&self, debug: bool) -> String {
        let permissions: String = self
            .permissions
            .iter()
            .map(|name| {
                let full = if name.contains('.') {
                    name.clone()
                } else {
                    format!("android.permission.{name}")
                };
                format!("  <uses-permission android:name=\"{}\"/>\n", escape(&full))
            })
            .collect();
        let icon = if self.icon.is_some() { " android:icon=\"@mipmap/icon\"" } else { "" };
        let Self { id, name, library, version, version_code, min_sdk, target_sdk, .. } = self;
        let (id, name, version) = (escape(id), escape(name), escape(version));
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="{id}"
    android:versionCode="{version_code}" android:versionName="{version}">
  <uses-sdk android:minSdkVersion="{min_sdk}" android:targetSdkVersion="{target_sdk}"/>
{permissions}  <application android:label="{name}"{icon} android:theme="@style/App"
      android:hasCode="false" android:debuggable="{debug}" android:supportsRtl="true"
      android:enableOnBackInvokedCallback="true" android:extractNativeLibs="false">
    <!-- When the system wants to create the activity anew, the process ends and starts again.
         Without `stateNotNeeded` it would not come back. -->
    <activity android:name="android.app.NativeActivity" android:exported="true"
        android:launchMode="singleTask" android:windowSoftInputMode="adjustResize"
        android:stateNotNeeded="true"
        android:configChanges="colorMode|density|fontScale|fontWeightAdjustment|keyboard|keyboardHidden|layoutDirection|locale|mcc|mnc|navigation|orientation|screenLayout|screenSize|smallestScreenSize|touchscreen|uiMode">
      <meta-data android:name="android.app.lib_name" android:value="{library}"/>
      <intent-filter>
        <action android:name="android.intent.action.MAIN"/>
        <category android:name="android.intent.category.LAUNCHER"/>
      </intent-filter>
    </activity>
  </application>
</manifest>
"#
        )
    }
}

fn is_color(text: &str) -> bool {
    let digits = text.strip_prefix('#').unwrap_or_default();
    digits.len() == 6 && digits.bytes().all(|digit| digit.is_ascii_hexdigit())
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")
}

fn collect(path: &Path, prefix: &str, out: &mut Vec<(String, PathBuf)>) -> std::io::Result<()> {
    let mut entries = fs::read_dir(path)?.collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            collect(&entry.path(), &format!("{name}/"), out)?;
        } else {
            out.push((name, entry.path()));
        }
    }
    Ok(())
}

struct Sdk {
    root: PathBuf,
    tools: PathBuf,
    platform: PathBuf,
    compilers: PathBuf,
}

impl Sdk {
    fn find() -> Result<Self> {
        let home = env::home_dir().unwrap_or_default();
        let variables = ["ANDROID_HOME", "ANDROID_SDK_ROOT"].into_iter().filter_map(env::var_os);
        let usual = ["Android/Sdk", "Library/Android/sdk", "AppData/Local/Android/Sdk"];
        let mut places = variables.map(PathBuf::from).chain(usual.map(|place| home.join(place)));
        let root = places.find(|place| place.join("build-tools").is_dir());
        let root = root.ok_or("the Android SDK was not found; set ANDROID_HOME")?;

        let compilers = match env::var_os("ANDROID_NDK_HOME") {
            Some(ndk) => PathBuf::from(ndk),
            None => newest(&root.join("ndk"), "")
                .ok_or("the NDK was not found; install it with the SDK manager")?,
        };
        let compilers = compilers.join("toolchains/llvm/prebuilt");
        Ok(Self {
            tools: newest(&root.join("build-tools"), "").ok_or("the SDK has no build tools")?,
            platform: newest(&root.join("platforms"), "android-")
                .ok_or("the SDK has no platform")?
                .join("android.jar"),
            compilers: newest(&compilers, "").ok_or("the NDK has no compilers")?.join("bin"),
            root,
        })
    }

    fn sign(&self, apk: &Path, release: bool, min_sdk: u64) -> Result {
        let own = env::var_os("MATERIAL_KEYSTORE").filter(|_| release);
        let password = env::var("MATERIAL_KEYSTORE_PASSWORD");
        let (key, password) = match own {
            Some(key) => {
                let password = password.map_err(|_| "MATERIAL_KEYSTORE_PASSWORD is not set")?;
                (PathBuf::from(key), password)
            }
            None => (debug_key()?, "android".into()),
        };
        output(
            Command::new(self.tools.join("apksigner"))
                .args(["sign", "--min-sdk-version", &min_sdk.to_string(), "--ks"])
                .arg(key)
                .args(["--ks-pass", "env:MATERIAL_PASSWORD", "--v4-signing-enabled", "false"])
                .env("MATERIAL_PASSWORD", password)
                .arg(apk),
        )
        .map(drop)
    }
}

fn debug_key() -> Result<PathBuf> {
    let path = env::home_dir().unwrap_or_default().join(".android/debug.keystore");
    if !path.exists() {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| failed("create", parent, &e))?;
        }
        output(
            Command::new("keytool")
                .args(["-genkeypair", "-alias", "androiddebugkey", "-keyalg", "RSA"])
                .args(["-validity", "10000", "-dname", "CN=Android Debug,O=Android,C=US"])
                .args(["-storepass", "android", "-keypass", "android", "-keystore"])
                .arg(&path),
        )?;
    }
    Ok(path)
}

fn newest(path: &Path, prefix: &str) -> Option<PathBuf> {
    let version = |name: &str| -> Option<Vec<u32>> {
        let numbers = name.strip_prefix(prefix)?.split(['.', '-']);
        Some(numbers.map_while(|number| number.parse().ok()).collect())
    };
    let directories = fs::read_dir(path).ok()?.flatten().filter(|entry| entry.path().is_dir());
    directories
        .filter_map(|entry| Some((version(entry.file_name().to_str()?)?, entry.path())))
        .max()
        .map(|(_, path)| path)
}
