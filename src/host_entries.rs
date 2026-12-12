// SPDX-License-Identifier: GPL-3.0-or-later
//! Menu entries on the host's desktop (ADR-0196): `warpine
//! --install-desktop-entries` writes a freedesktop `.desktop` entry, with its
//! icon, for each `.WAP` package in drive C's `WARPINE\APPS` folder, one for
//! the built-in `CMD.EXE` and one for the Workplace Shell when it is
//! installed, and the MIME type `application/x-warpine-package` for `.WAP`
//! files, opened by Warpine. No MIME type is claimed for `.exe`: Windows
//! programs share the extension and the `MZ` header (the maintainer's
//! choice, 2026-12-13). `--remove-desktop-entries` removes what it wrote:
//! every file is named `warpine-*`.
//!
//! The text of each file is built by pure functions (unit-tested); a
//! package's name and icon come from its manifest, which another program
//! may have written, so names are kept to one line and file names to safe
//! characters.

use std::path::{Path, PathBuf};

/// The MIME type of a `.WAP` package.
pub const PACKAGE_MIME: &str = "application/x-warpine-package";
/// Every file written starts so, and only those are removed.
const PREFIX: &str = "warpine-";
/// The icons' size, in pixels (the library's large size).
const ICON_PX: u32 = 32;
/// The longest name or comment put in an entry.
const MAX_TEXT: usize = 200;
/// The most packages given entries (a folder of junk stays bounded).
const MAX_PACKAGES: usize = 256;
/// The largest `.WAP` read for its manifest and icon.
const MAX_PACKAGE_BYTES: u64 = 256 << 20;

/// One menu entry to write.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// The file's stem after `warpine-` (safe characters only).
    pub id: String,
    pub name: String,
    pub comment: String,
    /// The program and its arguments, quoted when written.
    pub exec: Vec<String>,
    /// The icon's name in the hicolor theme (`warpine-<id>`), when it has one.
    pub icon: Option<String>,
    pub terminal: bool,
    /// MIME types it opens (`%f` is added to `exec` for them).
    pub mime: Vec<String>,
}

/// `s` as one line of at most `MAX_TEXT` characters, without control
/// characters (a manifest's name could hold a newline and a key of its own).
fn one_line(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).take(MAX_TEXT).collect()
}

/// `s` with only ASCII letters, digits, `.`, `_` and `-` (others as `_`).
pub fn safe_id(s: &str) -> String {
    s.chars().take(MAX_TEXT).map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') { c } else { '_' }).collect()
}

/// One argument of an `Exec` key, quoted as the Desktop Entry
/// Specification asks: in double quotes, `"`, `` ` ``, `$` and `\` escaped
/// with a backslash; `%` doubled (it starts a field code). The file's own
/// escaping then doubles each backslash.
pub fn exec_arg(arg: &str) -> String {
    let mut out = String::from("\"");
    for c in arg.chars() {
        match c {
            '"' | '`' | '$' | '\\' => { out.push('\\'); out.push(c); }
            '%' => out.push_str("%%"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out.push('"');
    // The general escape rule for string values: a backslash doubled.
    out.replace('\\', "\\\\")
}

/// The `.desktop` file of `e`.
pub fn desktop_file(e: &Entry) -> String {
    let mut exec: Vec<String> = e.exec.iter().map(|a| exec_arg(a)).collect();
    if !e.mime.is_empty() { exec.push("%f".into()); }
    let mut s = String::from("[Desktop Entry]\nType=Application\n");
    s += &format!("Name={}\n", one_line(&e.name));
    if !e.comment.is_empty() { s += &format!("Comment={}\n", one_line(&e.comment)); }
    s += &format!("Exec={}\n", exec.join(" "));
    if let Some(icon) = &e.icon { s += &format!("Icon={icon}\n"); }
    s += &format!("Terminal={}\n", e.terminal);
    s += "Categories=Utility;\n";
    if !e.mime.is_empty() { s += &format!("MimeType={};\n", e.mime.join(";")); }
    s += "X-Warpine=true\n";
    s
}

/// The shared-mime-info package naming `.WAP` files.
pub fn mime_xml() -> String {
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <mime-info xmlns=\"http://www.freedesktop.org/standards/shared-mime-info\">\n\
             \x20 <mime-type type=\"{PACKAGE_MIME}\">\n\
             \x20   <comment>Warpine application package</comment>\n\
             \x20   <glob pattern=\"*.wap\"/>\n\
             \x20   <glob pattern=\"*.WAP\"/>\n\
             \x20 </mime-type>\n\
             </mime-info>\n")
}

/// A package's entry and its icon (RGBA, `ICON_PX` square), read from the
/// `.WAP` at `path`; `None` when it is no readable package.
fn package_entry(path: &Path, warpine: &Path) -> Option<(Entry, Option<Vec<u8>>)> {
    use crate::wap::{manifest, zip::Archive};
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_PACKAGE_BYTES { return None; }
    let data = std::fs::read(path).ok()?;
    let archive = Archive::parse(&data).ok()?;
    let text = archive.read(archive.find(manifest::MANIFEST_NAME)?).ok()?;
    let m = manifest::parse(std::str::from_utf8(&text).ok()?).ok()?;
    let id = safe_id(&m.id);
    let icon = match &m.icon {
        Some(manifest::Icon::Library(name)) => crate::gui::icon_library::icon(name, ICON_PX)
            .filter(|i| i.size == ICON_PX).map(|i| i.rgba),
        Some(manifest::Icon::File(name)) => archive.find(name).and_then(|e| archive.read(e).ok())
            .and_then(|bytes| crate::loader::pointer_codec::decode_pointer_resource(&bytes))
            .filter(|p| p.width == ICON_PX && p.height == ICON_PX).map(|p| p.rgba),
        None => None,
    };
    let entry = Entry {
        icon: icon.as_ref().map(|_| format!("{PREFIX}{id}")),
        comment: format!("{} {} (an OS/2 program run by Warpine)", one_line(&m.name), one_line(&m.version)),
        name: m.name, id,
        exec: vec![warpine.display().to_string(), path.display().to_string()],
        terminal: false, mime: Vec::new(),
    };
    Some((entry, icon))
}

/// Every entry for drive C at `drive_c`, Warpine being `warpine`.
pub fn entries(drive_c: &Path, warpine: &Path) -> Vec<(Entry, Option<Vec<u8>>)> {
    let exe = warpine.display().to_string();
    let library = |name: &str| crate::gui::icon_library::icon(name, ICON_PX).filter(|i| i.size == ICON_PX).map(|i| i.rgba);
    let mut out = vec![
        (Entry { id: "cmd".into(), name: "OS/2 Command Prompt".into(), comment: "Warpine's built-in CMD.EXE".into(),
                 exec: vec![exe.clone(), "CMD.EXE".into()], icon: Some(format!("{PREFIX}cmd")), terminal: false,
                 mime: Vec::new() }, library("utilities-terminal")),
        (Entry { id: "package".into(), name: "Warpine Package".into(), comment: "Run an OS/2 application package".into(),
                 exec: vec![exe.clone()], icon: Some(format!("{PREFIX}package")), terminal: false,
                 mime: vec![PACKAGE_MIME.into()] }, library("package-x-generic")),
    ];
    let shell = drive_c.join("WARPINE/SHELL/WPSHELL.EXE");
    if shell.is_file() {
        out.push((Entry { id: "wpshell".into(), name: "Workplace Shell".into(),
                          comment: "The OS/2 desktop, run by Warpine".into(),
                          exec: vec![exe.clone(), shell.display().to_string(), "/DESKTOP".into()],
                          icon: Some(format!("{PREFIX}wpshell")), terminal: false, mime: Vec::new() },
                  library("user-desktop")));
    }
    if let Ok(dir) = std::fs::read_dir(drive_c.join("WARPINE/APPS")) {
        let mut wap: Vec<PathBuf> = dir.filter_map(Result::ok).map(|d| d.path())
            .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("wap"))).collect();
        wap.sort();
        out.extend(wap.iter().take(MAX_PACKAGES).filter_map(|p| package_entry(p, warpine))
            .map(|(mut e, icon)| { e.id = format!("pkg-{}", e.id); e.icon = e.icon.map(|_| format!("{PREFIX}{}", e.id)); (e, icon) }));
    }
    out
}

/// `rgba` (`ICON_PX` square) as a PNG.
fn png(rgba: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, ICON_PX, ICON_PX);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().ok()?;
        w.write_image_data(rgba).ok()?;
    }
    Some(out)
}

/// The data directory entries go under: `$XDG_DATA_HOME`, else
/// `~/.local/share`.
pub fn data_home() -> Option<PathBuf> {
    std::env::var_os("XDG_DATA_HOME").map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
}

/// Write the entries, icons and MIME package under `data`; the number of
/// entries written.
pub fn install(data: &Path, drive_c: &Path, warpine: &Path) -> std::io::Result<usize> {
    let apps = data.join("applications");
    let icons = data.join(format!("icons/hicolor/{ICON_PX}x{ICON_PX}/apps"));
    let mime = data.join("mime/packages");
    for d in [&apps, &icons, &mime] { std::fs::create_dir_all(d)?; }
    // Entries of packages since removed go first.
    remove_in(&apps, ".desktop")?;
    remove_in(&icons, ".png")?;
    let list = entries(drive_c, warpine);
    for (e, icon) in &list {
        std::fs::write(apps.join(format!("{PREFIX}{}.desktop", e.id)), desktop_file(e))?;
        if let (Some(name), Some(png)) = (&e.icon, icon.as_deref().and_then(png)) {
            std::fs::write(icons.join(format!("{name}.png")), png)?;
        }
    }
    std::fs::write(mime.join(format!("{PREFIX}package.xml")), mime_xml())?;
    Ok(list.len())
}

/// Remove every `warpine-*` file with suffix `ext` in `dir`.
fn remove_in(dir: &Path, ext: &str) -> std::io::Result<()> {
    let Ok(list) = std::fs::read_dir(dir) else { return Ok(()) };
    for d in list.filter_map(Result::ok) {
        let name = d.file_name().to_string_lossy().into_owned();
        if name.starts_with(PREFIX) && name.ends_with(ext) && d.file_type().is_ok_and(|t| t.is_file()) {
            std::fs::remove_file(d.path())?;
        }
    }
    Ok(())
}

/// Remove what [`install`] wrote under `data`.
pub fn remove(data: &Path) -> std::io::Result<()> {
    remove_in(&data.join("applications"), ".desktop")?;
    remove_in(&data.join(format!("icons/hicolor/{ICON_PX}x{ICON_PX}/apps")), ".png")?;
    remove_in(&data.join("mime/packages"), ".xml")
}

/// Ask the desktop to read the new files (best effort: the tools may be
/// missing; the entries are found on the next login anyway).
pub fn refresh_caches(data: &Path) {
    for (tool, arg) in [("update-desktop-database", data.join("applications")), ("update-mime-database", data.join("mime"))] {
        let _ = std::process::Command::new(tool).arg(arg).stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null()).status();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exec_arguments_are_quoted_and_escaped() {
        assert_eq!(exec_arg("/usr/bin/warpine"), "\"/usr/bin/warpine\"");
        assert_eq!(exec_arg("a b\"c$d`e"), "\"a b\\\\\"c\\\\$d\\\\`e\"");
        assert_eq!(exec_arg("C:\\X"), "\"C:\\\\\\\\X\"");
        assert_eq!(exec_arg("100%"), "\"100%%\"");
    }

    #[test]
    fn an_entry_keeps_its_name_on_one_line() {
        let e = Entry { id: "pkg-x".into(), name: "Evil\nExec=rm -rf ~".into(), comment: String::new(),
                        exec: vec!["/w".into(), "/a/X.WAP".into()], icon: Some("warpine-pkg-x".into()),
                        terminal: false, mime: vec![PACKAGE_MIME.into()] };
        let f = desktop_file(&e);
        assert!(f.contains("Name=EvilExec=rm -rf ~\n"), "{f}");
        assert_eq!(f.lines().filter(|l| l.starts_with("Exec=")).count(), 1);
        assert!(f.contains("Exec=\"/w\" \"/a/X.WAP\" %f\n") && f.contains("MimeType=application/x-warpine-package;\n"));
        assert_eq!(safe_id("org.ex/../a b"), "org.ex_.._a_b");
    }

    #[test]
    fn install_writes_entries_and_remove_takes_only_its_own() {
        let data = tempfile::tempdir().unwrap();
        let drive_c = tempfile::tempdir().unwrap();
        let apps = data.path().join("applications");
        std::fs::create_dir_all(&apps).unwrap();
        std::fs::write(apps.join("other.desktop"), "[Desktop Entry]\n").unwrap();
        let n = install(data.path(), drive_c.path(), Path::new("/opt/warpine")).unwrap();
        assert_eq!(n, 2, "CMD.EXE and the package runner; no shell, no packages");
        let cmd = std::fs::read_to_string(apps.join("warpine-cmd.desktop")).unwrap();
        assert!(cmd.contains("Exec=\"/opt/warpine\" \"CMD.EXE\"\n"), "{cmd}");
        assert!(data.path().join("icons/hicolor/32x32/apps/warpine-cmd.png").is_file());
        assert!(std::fs::read_to_string(data.path().join("mime/packages/warpine-package.xml")).unwrap().contains("*.wap"));
        remove(data.path()).unwrap();
        assert!(!apps.join("warpine-cmd.desktop").exists());
        assert!(apps.join("other.desktop").exists(), "another program's entry stays");
    }
}
