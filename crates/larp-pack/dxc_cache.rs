// What dxc made before, for the build scripts here and in `apps/larp`: `TEQUILA_DXC_CACHE=<folder>`, as the release action has it. Without it all is
// compiled as ever. By content: a program is taken from there when its source, whatever it may include, the options and the compiler are the same.
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

pub struct Cache {
    folder: Option<PathBuf>,
    /// The compiler and all headers.
    common: u64,
    /// Programs may include one another: by file name, all of that name.
    programs: BTreeMap<String, Vec<String>>,
}

impl Cache {
    pub fn new(dxc: &Path, shaders: &Path) -> Self {
        println!("cargo:rerun-if-env-changed=TEQUILA_DXC_CACHE");
        let folder = std::env::var_os("TEQUILA_DXC_CACHE").filter(|v| !v.is_empty()).map(PathBuf::from);
        let (mut common, mut programs) = (DefaultHasher::new(), BTreeMap::<String, Vec<String>>::new());
        if let Some(folder) = &folder {
            std::fs::create_dir_all(folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
            dxc.hash(&mut common);
            // (dxcompiler.dll does the work.)
            for file in [dxc.to_owned(), dxc.with_file_name("dxcompiler.dll"), dxc.with_file_name("dxil.dll")] {
                std::fs::metadata(file).ok().map(|m| m.len()).hash(&mut common);
            }
            let mut files = Vec::new();
            all(shaders, &mut files);
            files.sort();
            for file in files {
                let name = file.file_name().unwrap_or_default().to_string_lossy().into_owned();
                match file.extension().and_then(|e| e.to_str()) {
                    Some("hlsli" | "h") => (file.strip_prefix(shaders).ok(), text(&file)).hash(&mut common),
                    Some("hlsl") => programs.entry(name).or_default().push(text(&file)),
                    _ => {}
                }
            }
        }
        Self { folder, common: common.finish(), programs }
    }

    /// `to` out of the cache, or by `compile`, and then kept. `source`: the program's text; `with`: all that changes what comes out, the folder it
    /// includes from and the build script itself, in which the other options stand.
    pub fn make(&self, source: &str, with: &[&str], to: &Path, compile: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        let Some(folder) = &self.folder else { return compile() };
        let mut key = DefaultHasher::new();
        (self.common, source, with).hash(&mut key);
        let (mut open, mut seen) = (vec![source], BTreeSet::new());
        while let Some(text) = open.pop() {
            for name in text.lines().filter_map(|l| l.trim_start().strip_prefix("#include")?.split('"').nth(1)) {
                let name = name.rsplit('/').next().unwrap_or(name);
                if let Some(texts) = self.programs.get(name).filter(|_| seen.insert(name.to_owned())) {
                    texts.hash(&mut key);
                    open.extend(texts.iter().map(String::as_str));
                }
            }
        }
        let kept = folder.join(format!("{:016x}.dxil", key.finish()));
        // (Read and written, not copied: a copy keeps the old time, and `apps/larp` goes by that.)
        if let Ok(made) = std::fs::read(&kept) {
            return std::fs::write(to, made).map_err(|e| format!("{}: {e}", to.display()));
        }
        compile()?;
        // Another thread may make the same one: each has a file of its own until it is whole.
        let part = folder.join(format!("{:016x}.{:?}.part", key.finish(), std::thread::current().id()));
        let _ = std::fs::copy(to, &part).and_then(|_| std::fs::rename(&part, &kept));
        Ok(())
    }
}

fn text(file: &Path) -> String {
    std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

fn all(folder: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() { all(&path, files) } else { files.push(path) }
    }
}
