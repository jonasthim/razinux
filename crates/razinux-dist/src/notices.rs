//! Offline dependency notice collection from Cargo's resolved packages and pinned upstream texts.
use crate::{checksum, copy, fail, regular, relative, write};
use serde_json::{Value, json};
use std::{
    fs, io,
    path::{Path, PathBuf},
};
/// Project distribution policy. OR chooses an allowed licence; AND requires all terms.
pub fn allowed_expression(expression: &str) -> bool {
    struct Parser<'a> {
        tokens: Vec<&'a str>,
        at: usize,
    }
    impl Parser<'_> {
        fn atom(&mut self) -> Option<bool> {
            let token = *self.tokens.get(self.at)?;
            self.at += 1;
            if token == "(" {
                let value = self.or()?;
                if self.tokens.get(self.at) != Some(&")") {
                    return None;
                }
                self.at += 1;
                return Some(value);
            }
            if matches!(token, "AND" | "OR" | "WITH" | ")") {
                return None;
            }
            let mut allowed = matches!(
                token,
                "MIT"
                    | "Apache-2.0"
                    | "0BSD"
                    | "BSD-2-Clause"
                    | "BSD-3-Clause"
                    | "ISC"
                    | "Zlib"
                    | "Unlicense"
                    | "CC0-1.0"
                    | "OFL-1.1"
                    | "Ubuntu-font-1.0"
                    | "Unicode-3.0"
            );
            if self.tokens.get(self.at) == Some(&"WITH") {
                self.at += 1;
                let exception = *self.tokens.get(self.at)?;
                self.at += 1;
                allowed &= token == "Apache-2.0" && exception == "LLVM-exception";
            }
            Some(allowed)
        }
        fn and(&mut self) -> Option<bool> {
            let mut value = self.atom()?;
            while self.tokens.get(self.at) == Some(&"AND") {
                self.at += 1;
                let next = self.atom()?;
                value &= next;
            }
            Some(value)
        }
        fn or(&mut self) -> Option<bool> {
            let mut value = self.and()?;
            while self.tokens.get(self.at) == Some(&"OR") {
                self.at += 1;
                let next = self.and()?;
                value |= next;
            }
            Some(value)
        }
    }
    let normal = expression
        .replace('/', " OR ")
        .replace('(', " ( ")
        .replace(')', " ) ");
    let mut parser = Parser {
        tokens: normal.split_whitespace().collect(),
        at: 0,
    };
    parser.or() == Some(true) && parser.at == parser.tokens.len()
}
fn field<'a>(value: &'a Value, name: &str) -> io::Result<&'a str> {
    value[name]
        .as_str()
        .ok_or_else(|| fail(format!("missing dependency {name}")))
}
fn component(text: &str) -> io::Result<()> {
    if text.is_empty()
        || text == "."
        || text == ".."
        || !text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._+-".contains(&b))
    {
        return Err(fail("invalid dependency name or version"));
    }
    Ok(())
}
fn licence_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    fn walk(
        base: &Path,
        dir: &Path,
        out: &mut Vec<PathBuf>,
        in_licences: bool,
        in_fonts: bool,
    ) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let name = entry.file_name();
            let name = name
                .to_str()
                .ok_or_else(|| fail("non-UTF8 dependency filename"))?;
            let upper = name.to_ascii_uppercase();
            let kind = entry.file_type()?;
            let named = [
                "LICENSE",
                "LICENCE",
                "COPYING",
                "NOTICE",
                "UNLICENSE",
                "COPYRIGHT",
            ]
            .iter()
            .any(|prefix| upper.starts_with(prefix));
            if kind.is_dir() {
                walk(
                    base,
                    &path,
                    out,
                    in_licences || named,
                    in_fonts || name.eq_ignore_ascii_case("fonts"),
                )?;
            } else if (named
                || in_licences
                || (in_fonts && path.extension().is_some_and(|s| s == "txt")))
                && path.extension().is_none_or(|s| s != "rs")
            {
                regular(&path)?;
                let relative = path.strip_prefix(base).map_err(fail)?.to_owned();
                crate::relative(&relative)?;
                out.push(relative);
            }
        }
        Ok(())
    }
    let mut found = vec![];
    walk(root, root, &mut found, false, false)?;
    found.sort();
    found.dedup();
    Ok(found)
}
pub fn collect(source: &Path, output: &Path, metadata: &Value) -> io::Result<usize> {
    let packages = metadata["packages"]
        .as_array()
        .ok_or_else(|| fail("Cargo package metadata missing"))?;
    let pin_root = source.join("packaging/licenses");
    let pins: Value =
        serde_json::from_slice(&fs::read(pin_root.join("upstream-sources.json"))?).map_err(fail)?;
    let pins = pins
        .as_array()
        .ok_or_else(|| fail("upstream licence mappings missing"))?;
    let mut packages: Vec<_> = packages.iter().filter(|p| !p["source"].is_null()).collect();
    packages.sort_by_key(|p| format!("{}-{}", p["name"], p["version"]));
    let mut index = vec![];
    for package in packages {
        let name = field(package, "name")?;
        let version = field(package, "version")?;
        let expression = field(package, "license")?;
        component(name)?;
        component(version)?;
        if !allowed_expression(expression) {
            return Err(fail(format!(
                "unreviewed or restricted dependency licence: {name} {expression}"
            )));
        }
        let root = Path::new(field(package, "manifest_path")?)
            .parent()
            .ok_or_else(|| fail("dependency root missing"))?;
        let destination = output.join(format!("{name}-{version}"));
        let mut included = vec![];
        for path in licence_files(root)? {
            let full = root.join(&path);
            let text = fs::read_to_string(&full)?;
            if text.trim().is_empty() {
                return Err(fail("empty dependency licence text"));
            }
            copy(&full, &destination.join(&path), 0o644)?;
            included
                .push(json!({"path":path,"sha256":checksum(&full)?,"origin":"published crate"}));
        }
        if let Some(license_file) = package["license_file"].as_str() {
            let license_file = Path::new(license_file);
            let path = if license_file.is_absolute() {
                license_file.strip_prefix(root).map_err(fail)?
            } else {
                license_file
            };
            relative(path)?;
            if !destination.join(path).exists() {
                regular(&root.join(path))?;
                let text = fs::read_to_string(root.join(path))?;
                if text.trim().is_empty() {
                    return Err(fail("empty declared licence file"));
                }
                copy(&root.join(path), &destination.join(path), 0o644)?;
                included.push(json!({"path":path,"sha256":checksum(&root.join(path))?,"origin":"declared licence file"}));
            }
        }
        if let Some(pin) = pins
            .iter()
            .find(|p| p["name"] == name && p["version"] == version)
        {
            if pin["declared_license"] != expression {
                return Err(fail("pinned licence declaration changed"));
            }
            let vcs: Value = serde_json::from_slice(&fs::read(root.join(".cargo_vcs_info.json"))?)
                .map_err(fail)?;
            if pin["commit"] != vcs["git"]["sha1"] {
                return Err(fail("pinned licence source revision changed"));
            }
            for (number, file) in pin["files"]
                .as_array()
                .ok_or_else(|| fail("pinned licence files missing"))?
                .iter()
                .enumerate()
            {
                let path = Path::new(field(file, "path")?);
                relative(path)?;
                let full = pin_root.join(path);
                regular(&full)?;
                if checksum(&full)? != field(file, "sha256")? {
                    return Err(fail("pinned licence checksum mismatch"));
                }
                let text = fs::read_to_string(&full)?;
                if text.trim().is_empty() {
                    return Err(fail("empty pinned licence text"));
                }
                let name = path
                    .file_name()
                    .ok_or_else(|| fail("pinned licence filename missing"))?;
                let target =
                    PathBuf::from("upstream").join(format!("{number}-{}", name.to_string_lossy()));
                copy(&full, &destination.join(&target), 0o644)?;
                included.push(json!({"path":target,"sha256":file["sha256"],"origin":file["url"]}));
            }
        }
        if included.is_empty() {
            return Err(fail(format!(
                "dependency has no licence texts: {name} {version}"
            )));
        }
        index.push(json!({"name":name,"version":version,"declared_license":expression,"authors":package["authors"],"repository":package["repository"],"source":package["source"],"files":included}));
    }
    if index.is_empty() {
        return Err(fail("no dependency notices collected"));
    }
    write(
        &output.join("index.json"),
        &serde_json::to_vec_pretty(&index).map_err(fail)?,
        0o644,
    )?;
    Ok(index.len())
}
