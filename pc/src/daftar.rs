//! The entry in the Windows list of installed apps. Windows takes a Setup that adds
//! none for a failed one and warns about it. The game removes itself through it.
use std::{
    env,
    ffi::{c_void, OsStr},
    fs, io,
    os::windows::ffi::OsStrExt,
    path::Path,
    process::Command,
    ptr::null_mut,
};

const LIST: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\";
/// HKEY_CURRENT_USER
const USER: isize = 0x80000001u32 as i32 as isize;

/// SHFILEOPSTRUCTW
#[repr(C)]
struct FileJob {
    owner: isize,
    job: u32,
    from: *const u16,
    to: *const u16,
    flags: u16,
    aborted: i32,
    names: *mut c_void,
    title: *const u16,
}
#[link(name = "advapi32")]
extern "system" {
    fn RegSetKeyValueW(
        root: isize,
        key: *const u16,
        name: *const u16,
        kind: u32,
        data: *const c_void,
        size: u32,
    ) -> i32;
    fn RegGetValueW(
        root: isize,
        key: *const u16,
        name: *const u16,
        flags: u32,
        kind: *mut u32,
        data: *mut c_void,
        size: *mut u32,
    ) -> i32;
    fn RegDeleteTreeW(root: isize, key: *const u16) -> i32;
}
#[link(name = "shell32")]
extern "system" {
    fn SHFileOperationW(job: *mut FileJob) -> i32;
}
#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(owner: isize, message: *const u16, title: *const u16, flags: u32) -> i32;
}
pub fn w(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain([0]).collect()
}
/// True for "Yes".
pub fn ask(title: &str, msg: &str, flags: u32) -> bool {
    unsafe { MessageBoxW(0, w(msg).as_ptr(), w(title).as_ptr(), flags) == 6 }
}
fn check(code: i32) -> io::Result<()> {
    if code == 0 {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(code))
    }
}
fn name(dir: &Path) -> String {
    dir.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
fn key(dir: &Path) -> Vec<u16> {
    w(LIST.to_owned() + &name(dir))
}
fn read(key: &[u16], name: &str) -> Option<String> {
    let mut data = [0u16; 1024];
    let mut size = size_of_val(&data) as u32;
    let text = 2;
    let code = unsafe {
        RegGetValueW(
            USER,
            key.as_ptr(),
            w(name).as_ptr(),
            text,
            null_mut(),
            data.as_mut_ptr().cast(),
            &mut size,
        )
    };
    (code == 0).then(|| String::from_utf16_lossy(&data[..(size as usize / 2).saturating_sub(1)]))
}
/// Tells Windows about a new installation. `game` is the exe in its own folder.
pub fn add(game: &Path, link: Option<&Path>) -> io::Result<()> {
    let dir = game.parent().unwrap();
    let key = key(dir);
    let set = |name: &str, kind: u32, data: *const c_void, size: usize| {
        check(unsafe {
            RegSetKeyValueW(
                USER,
                key.as_ptr(),
                w(name).as_ptr(),
                kind,
                data,
                size as u32,
            )
        })
    };
    let link = link.map(|l| l.display().to_string()).unwrap_or_default();
    for (field, text) in [
        ("DisplayName", name(dir)),
        ("DisplayVersion", env!("CARGO_PKG_VERSION").into()),
        ("Publisher", "jatikur13-dev".into()),
        ("DisplayIcon", game.display().to_string()),
        ("InstallLocation", dir.display().to_string()),
        ("UninstallString", format!("\"{}\" --hapus", game.display())),
        ("Pintasan", link),
    ] {
        let text = w(text);
        set(field, 1, text.as_ptr().cast(), text.len() * 2)?
    }
    // 1057 is Indonesian.
    for (field, n) in [("Language", 1057u32), ("NoModify", 1), ("NoRepair", 1)] {
        set(field, 4, (&raw const n).cast(), 4)?
    }
    Ok(())
}
/// Removes an installation made by the Setup, and nothing else. `undo` keeps the files
/// in the Recycle Bin, where a teacher can still find edited questions.
fn remove(dir: &Path, undo: bool) -> io::Result<()> {
    let key = key(dir);
    if name(dir).is_empty() || read(&key, "InstallLocation") != Some(dir.display().to_string()) {
        return Err(io::Error::other("Folder ini tidak dibuat oleh pemasang."));
    }
    let link = read(&key, "Pintasan").filter(|l| l.ends_with(".lnk"));
    // The list of paths ends with an empty one.
    let from = [w(dir), vec![0]].concat();
    // Silent, no questions, no error window. 0x40 is the Recycle Bin, and 0x4000 asks
    // first when Windows would have to delete for good.
    let mut job = FileJob {
        owner: 0,
        job: 3,
        from: from.as_ptr(),
        to: null_mut(),
        flags: 0x0414 | if undo { 0x4040 } else { 0 },
        aborted: 0,
        names: null_mut(),
        title: null_mut(),
    };
    let code = unsafe { SHFileOperationW(&mut job) };
    if code != 0 || job.aborted != 0 || dir.exists() {
        return Err(io::Error::other(
            "Folder masih dipakai. Tutup game dulu, lalu coba lagi.",
        ));
    }
    if let Some(link) = link {
        let _ = fs::remove_file(link);
    }
    check(unsafe { RegDeleteTreeW(USER, key.as_ptr()) })
}
/// `--hapus`. A running exe locks its own folder, so a copy of it does the work.
pub fn leave(dir: Option<&str>) -> io::Result<()> {
    let Some(dir) = dir.map(Path::new) else {
        let me = env::current_exe()?;
        // A new folder each time: Windows also loads DLLs that lie beside an exe.
        let now = std::time::UNIX_EPOCH
            .elapsed()
            .unwrap_or_default()
            .as_nanos();
        let own = env::temp_dir().join(format!("psj-hapus-{now}"));
        fs::create_dir(&own)?;
        let copy = own.join("Hapus-Petualangan-Si-Jenius.exe");
        fs::copy(&me, &copy)?;
        let mut run = Command::new(copy);
        run.arg("--hapus").arg(me.parent().unwrap());
        run.current_dir(env::temp_dir()).spawn()?;
        return Ok(());
    };
    let title = name(dir);
    let question = format!("Hapus {title} dari Windows?\n\n{}\n\nFolder itu dipindahkan ke Recycle Bin, jadi soal yang pernah kamu ubah masih bisa dikembalikan.", dir.display());
    if ask(&title, &question, 0x124) {
        match remove(dir, true) {
            Ok(()) => ask(&title, "Game sudah dihapus.", 0x40),
            Err(e) => ask(&title, &format!("Game belum dihapus.\n\n{e}"), 0x10),
        };
    }
    Ok(())
}

/// Installs, lists and removes a made-up copy of the game.
#[test]
fn terdaftar_lalu_terhapus() {
    let base = env::temp_dir().join(format!("psj-uji-{}", std::process::id()));
    let dir = base.join(format!("Uji Petualangan Si Jenius {}", std::process::id()));
    let (game, link) = (dir.join("Game.exe"), base.join("Uji.lnk"));
    fs::create_dir_all(dir.join("bank")).unwrap();
    for file in [&game, &link, &dir.join("bank/soal.jsonl")] {
        fs::write(file, "x").unwrap()
    }
    // A folder that the Setup did not make stays, whatever its name.
    assert!(remove(&dir, false).is_err() && game.exists());
    add(&game, Some(&link)).unwrap();
    let list = key(&dir);
    for field in ["DisplayName", "DisplayVersion", "Publisher"] {
        assert!(!read(&list, field).unwrap().is_empty())
    }
    assert!(read(&list, "UninstallString")
        .unwrap()
        .ends_with("Game.exe\" --hapus"));
    let twin = base.join("lain").join(dir.file_name().unwrap());
    fs::create_dir_all(&twin).unwrap();
    assert!(remove(&twin, false).is_err() && twin.exists());
    remove(&dir, false).unwrap();
    assert!(!dir.exists() && !link.exists() && read(&list, "DisplayName").is_none());
    fs::remove_dir_all(base).unwrap()
}
